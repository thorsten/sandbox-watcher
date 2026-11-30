//! Network activity of a sandbox container, read from the logs sandbox keeps
//! inside it: the same files `sandbox-container-tools network diagnostics`
//! prints, read with one `cat` script instead of a Node process.
//!
//! Parsers are ports of sandbox 0.74.0's `network-diagnostics` module and
//! stay line-compatible with it. See `fixtures/sandbox-logs/README.md`.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::adapter::{ExecRequest, RuntimeAdapter};
use crate::model::{NetworkEntry, NetworkStatus, SandboxContainer};
use crate::sandbox::{
    CONTAINER_TOOLS_PATH, DNS_LOG_PATH, FIREWALL_LOG_PATH, PROXY_ACCESS_LOG_PATH,
};
use crate::timestamp::{Duration, Timestamp};

/// Log files sandbox exposes via `network diagnostic <source>` and, since
/// 0.74.0, together as one JSON document via `network diagnostics`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NetworkSource {
    Firewall,
    Dns,
    ProxyAccess,
}

impl NetworkSource {
    pub fn as_str(self) -> &'static str {
        match self {
            NetworkSource::Firewall => "firewall",
            NetworkSource::Dns => "dns",
            NetworkSource::ProxyAccess => "proxy-access",
        }
    }

    /// The file inside the container, root-owned
    /// (`src/platform/container-system/diagnostics.ts`).
    pub fn log_path(self) -> &'static str {
        match self {
            NetworkSource::Firewall => FIREWALL_LOG_PATH,
            NetworkSource::Dns => DNS_LOG_PATH,
            NetworkSource::ProxyAccess => PROXY_ACCESS_LOG_PATH,
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        match key {
            "firewall" => Some(NetworkSource::Firewall),
            "dns" => Some(NetworkSource::Dns),
            "proxy-access" => Some(NetworkSource::ProxyAccess),
            _ => None,
        }
    }

    /// The container tool's command for one log. Sandbox itself reads all
    /// logs with `network diagnostics` since 0.74.0. Kept for the event
    /// filter and the fixtures README; the watcher reads the files with
    /// [`logs_command`].
    pub fn command(self) -> Vec<String> {
        vec![
            CONTAINER_TOOLS_PATH.into(),
            "network".into(),
            "diagnostic".into(),
            self.as_str().into(),
        ]
    }

    const ALL: [NetworkSource; 3] = [
        NetworkSource::Firewall,
        NetworkSource::Dns,
        NetworkSource::ProxyAccess,
    ];
}

/// Prefix of sandbox's diagnostic execs (`sandbox network logs`), filtered
/// from the event stream so a user running it does not trigger refreshes.
/// Covers `network diagnostic <source>` (up to 0.73) and the bundle command
/// `network diagnostics` (0.74.0, `container-diagnostic-commands.ts`).
pub const DIAGNOSTIC_COMMAND_PREFIX: &str = "sandbox-container-tools network diagnostic";

/// `$0` of the log reading script, filtered from the event stream by the
/// `sandbox-watcher-` prefix.
pub const NETWORK_SENTINEL: &str = "sandbox-watcher-network";

/// Marker line between the three logs in the script output.
const SECTION_MARKER: &str = "--- sandbox-watcher-network ";

/// One exec that prints all three logs, each after a marker line
/// `--- sandbox-watcher-network <source> <state>` where state is `ok`,
/// `missing` (sandbox has not written the file, nothing recorded) or
/// `denied` (exists but unreadable, counted as failed). Runs as root like
/// sandbox's own diagnostic.
pub fn logs_command() -> Vec<String> {
    let mut script = String::new();
    for source in NetworkSource::ALL {
        let name = source.as_str();
        let path = source.log_path();
        script.push_str(&format!(
            "f='{path}'; if [ ! -e \"$f\" ]; then echo '{SECTION_MARKER}{name} missing'; \
             elif [ -r \"$f\" ]; then echo '{SECTION_MARKER}{name} ok'; cat \"$f\"; echo; \
             else echo '{SECTION_MARKER}{name} denied'; fi; "
        ));
    }
    script.push_str("exit 0");
    vec!["sh".into(), "-c".into(), script, NETWORK_SENTINEL.into()]
}

/// Parse [`logs_command`] output into the raw log per source. `Err` means
/// the file exists but could not be read.
pub fn parse_logs(output: &str) -> BTreeMap<NetworkSource, std::result::Result<String, String>> {
    let mut logs = BTreeMap::new();
    let mut current: Option<NetworkSource> = None;
    for line in output.lines() {
        if let Some(rest) = line.strip_prefix(SECTION_MARKER) {
            let mut words = rest.split_whitespace();
            let (Some(key), Some(state)) = (words.next(), words.next()) else {
                continue;
            };
            let Some(source) = NetworkSource::from_key(key) else {
                continue;
            };
            let value = match state {
                "ok" | "missing" => Ok(String::new()),
                other => Err(format!("{} is {other}", source.log_path())),
            };
            current = value.is_ok().then_some(source);
            logs.insert(source, value);
            continue;
        }
        if let Some(source) = current
            && let Some(Ok(text)) = logs.get_mut(&source)
        {
            text.push_str(line);
            text.push('\n');
        }
    }
    logs
}

/// Network entries of one container plus notes about collection quality.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkReport {
    pub container_id: String,
    pub collected_at: Timestamp,
    pub entries: Vec<NetworkEntry>,
    /// Sources that returned content none of our parsers understood. A sign
    /// that the sandbox release in the container is newer than we tested.
    pub unparsed_sources: Vec<NetworkSource>,
    /// Sources whose exec failed (container tools missing, exec denied).
    pub failed_sources: Vec<NetworkSource>,
}

// ---------------------------------------------------------------------------
// Firewall (tcpdump) log
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct BlockedRequest {
    pub at: Timestamp,
    pub dst_ip: String,
    pub dst_port: u16,
}

fn split_ip_port(token: &str) -> Option<(&str, u16)> {
    let (ip, port) = token.rsplit_once('.')?;
    let port = port.parse().ok()?;
    if ip.split('.').count() != 4 || !ip.split('.').all(|o| o.parse::<u8>().is_ok()) {
        return None;
    }
    Some((ip, port))
}

fn epoch_seconds(value: &str) -> Option<Timestamp> {
    let secs: f64 = value.parse().ok()?;
    if !secs.is_finite() || secs < 0.0 {
        return None;
    }
    Timestamp::from_unix_millis((secs * 1000.0).round() as i64)
}

/// Parse tcpdump IPv4 lines: `<epoch> IP <src>.<port> > <dst>.<port>: ...`.
/// IPv6 lines are skipped, as in sandbox.
pub fn parse_firewall_log(raw: &str) -> Vec<BlockedRequest> {
    raw.lines()
        .filter_map(|line| {
            let mut t = line.split_whitespace();
            let at = epoch_seconds(t.next()?)?;
            if t.next()? != "IP" {
                return None;
            }
            split_ip_port(t.next()?)?;
            if t.next()? != ">" {
                return None;
            }
            let dst = t.next()?.trim_end_matches(':');
            let (dst_ip, dst_port) = split_ip_port(dst)?;
            Some(BlockedRequest {
                at,
                dst_ip: dst_ip.to_string(),
                dst_port,
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Proxy (squid) log
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct ProxyRequest {
    pub at: Timestamp,
    pub domain: String,
    pub port: u16,
    pub status: NetworkStatus,
}

fn domain_port(method: &str, url: &str) -> Option<(String, u16)> {
    if method == "CONNECT" {
        let (host, port) = url.rsplit_once(':')?;
        return Some((host.to_ascii_lowercase(), port.parse().ok()?));
    }
    let (scheme, rest) = url.split_once("://")?;
    let default_port = match scheme {
        "https" => 443,
        "http" => 80,
        _ => return None,
    };
    let authority = rest.split('/').next()?;
    let authority = authority.rsplit('@').next()?;
    match authority.rsplit_once(':') {
        Some((host, port)) if !host.contains(']') || host.ends_with(']') => Some((
            host.to_ascii_lowercase(),
            port.parse().unwrap_or(default_port),
        )),
        _ => Some((authority.to_ascii_lowercase(), default_port)),
    }
}

/// Parse squid native access log lines.
pub fn parse_proxy_log(raw: &str) -> Vec<ProxyRequest> {
    raw.lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 7 {
                return None;
            }
            let at = epoch_seconds(f[0])?;
            let squid_status = f[3].split('/').next().unwrap_or("");
            let (domain, port) = domain_port(f[5], f[6])?;
            let status = if squid_status == "TCP_DENIED" {
                NetworkStatus::Blocked
            } else {
                NetworkStatus::Allowed
            };
            Some(ProxyRequest {
                at,
                domain,
                port,
                status,
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// DNS (dnsmasq) log
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct DnsLine {
    pub at: Timestamp,
    pub domain: String,
    /// `reply X is <value>`: the value. `config X is <value>`: the value.
    pub value: String,
    pub blocked: bool,
}

/// Month number for a syslog month name, abbreviated or in full, any case.
fn month_number(name: &str) -> Option<u8> {
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    let name = name.to_ascii_lowercase();
    let index = MONTHS
        .iter()
        .position(|full| name == *full || name == full[..3])?;
    Some(index as u8 + 1)
}

/// Parse a syslog timestamp like `Feb 16 14:11:39` using the reference year.
/// Dates more than a day in the future roll back one year.
pub fn parse_syslog_timestamp(fields: &[&str], reference: Timestamp) -> Option<Timestamp> {
    let [month, day, time] = fields else {
        return None;
    };
    let month = month_number(month)?;
    let day: u8 = day.parse().ok()?;
    let mut clock = time.split(':').map(|part| part.parse::<u8>().ok());
    let (Some(Some(hour)), Some(Some(minute)), Some(Some(second)), None) =
        (clock.next(), clock.next(), clock.next(), clock.next())
    else {
        return None;
    };
    let parse = |year: i32| Timestamp::from_ymd_hms(year, month, day, hour, minute, second);
    let year = reference.utc().year();
    let candidate = parse(year)?;
    if candidate > reference + Duration::days(1) {
        parse(year - 1)
    } else {
        Some(candidate)
    }
}

/// Parse dnsmasq `reply` and `config` lines.
pub fn parse_dns_log(raw: &str, reference: Timestamp) -> Vec<DnsLine> {
    raw.lines()
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            // Mon DD HH:MM:SS dnsmasq[pid]: <verb> <domain> is <value>
            let verb_index = fields
                .iter()
                .position(|f| *f == "reply" || *f == "config")?;
            let domain = fields.get(verb_index + 1)?;
            if fields.get(verb_index + 2).copied() != Some("is") {
                return None;
            }
            let value = fields.get(verb_index + 3)?;
            let at = parse_syslog_timestamp(&fields[..fields.len().min(3)], reference)
                .unwrap_or(reference);
            Some(DnsLine {
                at,
                domain: domain.to_ascii_lowercase(),
                value: value.to_string(),
                blocked: fields[verb_index] == "config",
            })
        })
        .collect()
}

fn is_ip(value: &str) -> bool {
    value.parse::<std::net::IpAddr>().is_ok()
}

/// Most recent domain seen for each IP.
pub fn ip_to_domain(lines: &[DnsLine]) -> HashMap<String, String> {
    let mut latest: HashMap<String, (Timestamp, String)> = HashMap::new();
    for line in lines.iter().filter(|l| !l.blocked && is_ip(&l.value)) {
        let entry = latest
            .entry(line.value.clone())
            .or_insert_with(|| (line.at, line.domain.clone()));
        if line.at >= entry.0 {
            *entry = (line.at, line.domain.clone());
        }
    }
    latest
        .into_iter()
        .map(|(ip, (_, domain))| (ip, domain))
        .collect()
}

// ---------------------------------------------------------------------------
// Aggregation
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Agg {
    count: u64,
    last_seen: Option<Timestamp>,
}

impl Agg {
    fn add(&mut self, at: Timestamp) {
        self.count += 1;
        self.last_seen = Some(self.last_seen.map_or(at, |s| s.max(at)));
    }
}

/// Combine the three logs into entries the way `sandbox network logs` does:
/// firewall hits (resolved to domains via DNS replies when possible), proxy
/// requests, then DNS-only domains not already covered by the proxy.
pub fn build_entries(
    container_id: &str,
    firewall: &[BlockedRequest],
    proxy: &[ProxyRequest],
    dns: &[DnsLine],
) -> Vec<NetworkEntry> {
    let names = ip_to_domain(dns);
    let mut entries = Vec::new();

    let mut fw: BTreeMap<(String, u16), Agg> = BTreeMap::new();
    for r in firewall {
        fw.entry((r.dst_ip.clone(), r.dst_port))
            .or_default()
            .add(r.at);
    }
    for ((ip, port), agg) in fw {
        entries.push(NetworkEntry {
            container_id: container_id.into(),
            destination: names.get(&ip).cloned().unwrap_or_else(|| ip.clone()),
            dst_ip: Some(ip),
            port,
            count: agg.count,
            last_seen: agg.last_seen,
            status: NetworkStatus::Blocked,
        });
    }

    let mut px: BTreeMap<(String, u16, NetworkStatus), Agg> = BTreeMap::new();
    for r in proxy {
        px.entry((r.domain.clone(), r.port, r.status))
            .or_default()
            .add(r.at);
    }
    let proxy_domains: std::collections::HashSet<&str> =
        proxy.iter().map(|r| r.domain.as_str()).collect();
    let proxy_blocked: std::collections::HashSet<&str> = proxy
        .iter()
        .filter(|r| r.status == NetworkStatus::Blocked)
        .map(|r| r.domain.as_str())
        .collect();
    for ((domain, port, status), agg) in px {
        entries.push(NetworkEntry {
            container_id: container_id.into(),
            destination: domain,
            dst_ip: None,
            port,
            count: agg.count,
            last_seen: agg.last_seen,
            status,
        });
    }

    let mut dns_blocked: BTreeMap<String, Agg> = BTreeMap::new();
    let mut dns_allowed: BTreeMap<String, Agg> = BTreeMap::new();
    for line in dns {
        if line.blocked {
            dns_blocked
                .entry(line.domain.clone())
                .or_default()
                .add(line.at);
        } else if is_ip(&line.value) {
            dns_allowed
                .entry(line.domain.clone())
                .or_default()
                .add(line.at);
        }
    }
    for (domain, agg) in dns_blocked {
        if proxy_blocked.contains(domain.as_str()) {
            continue;
        }
        entries.push(NetworkEntry {
            container_id: container_id.into(),
            destination: domain,
            dst_ip: None,
            port: 0,
            count: agg.count,
            last_seen: agg.last_seen,
            status: NetworkStatus::Blocked,
        });
    }
    for (domain, agg) in dns_allowed {
        if proxy_domains.contains(domain.as_str()) {
            continue;
        }
        entries.push(NetworkEntry {
            container_id: container_id.into(),
            destination: domain,
            dst_ip: None,
            port: 0,
            count: agg.count,
            last_seen: agg.last_seen,
            status: NetworkStatus::Allowed,
        });
    }

    entries.sort_by(|a, b| {
        (b.status == NetworkStatus::Blocked)
            .cmp(&(a.status == NetworkStatus::Blocked))
            .then_with(|| b.count.cmp(&a.count))
            .then_with(|| a.destination.cmp(&b.destination))
    });
    entries
}

/// Does this raw log contain anything other than blank lines and sandbox's
/// "nothing recorded" placeholders?
fn has_content(raw: &str) -> bool {
    raw.lines().map(str::trim).any(|l| {
        !l.is_empty()
            && !l.starts_with("No blocked requests recorded")
            && !l.starts_with("Proxy log file not found")
    })
}

// ---------------------------------------------------------------------------
// Collection
// ---------------------------------------------------------------------------

/// Read and combine the network logs of one running container: one exec.
pub async fn collect(
    adapter: &Arc<dyn RuntimeAdapter>,
    container: &SandboxContainer,
    now: Timestamp,
) -> NetworkReport {
    let id = container.id.as_str();
    let logs = match adapter
        .exec(id, ExecRequest::new(logs_command()).as_root())
        .await
    {
        Ok(output) if output.exit_code == 0 => parse_logs(&output.stdout),
        _ => BTreeMap::new(),
    };

    let mut failed = Vec::new();
    let mut unparsed = Vec::new();
    let mut take = |source: NetworkSource| match logs.get(&source) {
        Some(Ok(raw)) => raw.clone(),
        _ => {
            failed.push(source);
            String::new()
        }
    };
    let firewall_raw = take(NetworkSource::Firewall);
    let dns_raw = take(NetworkSource::Dns);
    let proxy_raw = take(NetworkSource::ProxyAccess);

    let firewall = parse_firewall_log(&firewall_raw);
    let proxy = parse_proxy_log(&proxy_raw);
    let dns = parse_dns_log(&dns_raw, now);
    if has_content(&firewall_raw) && firewall.is_empty() {
        unparsed.push(NetworkSource::Firewall);
    }
    if has_content(&proxy_raw) && proxy.is_empty() {
        unparsed.push(NetworkSource::ProxyAccess);
    }
    // dnsmasq logs plenty of lines that are not replies; only flag it when
    // there is content but no query/reply vocabulary at all.
    if has_content(&dns_raw) && dns.is_empty() && !dns_raw.contains("dnsmasq") {
        unparsed.push(NetworkSource::Dns);
    }

    NetworkReport {
        container_id: id.to_string(),
        collected_at: now,
        entries: build_entries(id, &firewall, &proxy, &dns),
        unparsed_sources: unparsed,
        failed_sources: failed,
    }
}

/// Collect reports for every running container, concurrently.
pub async fn collect_all(
    adapter: &Arc<dyn RuntimeAdapter>,
    containers: &[SandboxContainer],
    now: Timestamp,
) -> Vec<NetworkReport> {
    let running = containers.iter().filter(|c| c.state.is_running());
    futures::future::join_all(running.map(|c| collect(adapter, c, now))).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference() -> Timestamp {
        Timestamp::from_ymd_hms(2026, 10, 30, 12, 0, 0).unwrap()
    }

    #[test]
    fn syslog_timestamps_use_reference_year_and_roll_back() {
        let at = parse_syslog_timestamp(&["Oct", "30", "08:00:05"], reference()).unwrap();
        assert_eq!(at.to_rfc3339(), "2026-10-30T08:00:05Z");
        // December in a January log belongs to the previous year.
        let jan = Timestamp::from_ymd_hms(2027, 1, 2, 0, 0, 0).unwrap();
        let at = parse_syslog_timestamp(&["Dec", "31", "23:00:00"], jan).unwrap();
        assert_eq!(at.utc().year(), 2026);
        assert!(parse_syslog_timestamp(&["nope"], reference()).is_none());
        let full = parse_syslog_timestamp(&["october", "2", "8:00:05"], reference()).unwrap();
        assert_eq!(full.to_rfc3339(), "2026-10-02T08:00:05Z");
        for bad in [
            ["Okt", "30", "08:00:05"],
            ["Oct", "32", "08:00:05"],
            ["Oct", "30", "08:00"],
            ["Oct", "30", "08:00:05:01"],
            ["Oct", "30", "25:00:05"],
        ] {
            assert!(
                parse_syslog_timestamp(&bad, reference()).is_none(),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn proxy_url_parsing_matches_sandbox() {
        assert_eq!(
            domain_port("CONNECT", "Registry.NPMJS.org:443"),
            Some(("registry.npmjs.org".into(), 443))
        );
        assert_eq!(
            domain_port("GET", "http://example.com/path"),
            Some(("example.com".into(), 80))
        );
        assert_eq!(
            domain_port("GET", "https://tracker.example:8443/pixel"),
            Some(("tracker.example".into(), 8443))
        );
        assert_eq!(domain_port("GET", "ftp://x/y"), None);
        assert_eq!(domain_port("CONNECT", "noport"), None);
    }

    #[test]
    fn firewall_lines_need_ipv4_shape() {
        assert!(parse_firewall_log("1.0 IP6 ::1.1 > ::2.2: x").is_empty());
        assert!(parse_firewall_log("garbage").is_empty());
        let r =
            parse_firewall_log("1761810001.5 IP 172.17.0.2.51234 > 93.184.216.34.443: Flags [S]");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].dst_port, 443);
        assert_eq!(r[0].at.unix_millis(), 1_761_810_001_500);
    }

    #[test]
    fn logs_command_reads_all_three_files_in_one_exec() {
        let cmd = logs_command();
        assert_eq!(cmd[0], "sh");
        assert_eq!(cmd.last().unwrap(), NETWORK_SENTINEL);
        assert!(NETWORK_SENTINEL.starts_with("sandbox-watcher-"));
        for source in NetworkSource::ALL {
            assert!(cmd[2].contains(source.log_path()), "{source:?}");
        }
        assert!(!cmd[2].contains(CONTAINER_TOOLS_PATH), "no Node process");
    }

    #[test]
    fn parses_log_sections_and_states() {
        let out = "--- sandbox-watcher-network firewall missing\n\
--- sandbox-watcher-network dns ok\n\
Oct 30 08:00:05 dnsmasq[12]: reply example.com is 93.184.216.34\n\
\n\
--- sandbox-watcher-network proxy-access denied\n";
        let logs = parse_logs(out);
        assert_eq!(logs[&NetworkSource::Firewall], Ok(String::new()));
        assert_eq!(
            logs[&NetworkSource::Dns].as_deref().unwrap(),
            "Oct 30 08:00:05 dnsmasq[12]: reply example.com is 93.184.216.34\n\n"
        );
        assert!(logs[&NetworkSource::ProxyAccess].is_err());
        assert!(parse_logs("garbage\n").is_empty());
    }

    #[test]
    fn has_content_ignores_placeholders() {
        assert!(!has_content("No blocked requests recorded.\n"));
        assert!(!has_content("\n\n"));
        assert!(has_content("something\n"));
    }
}

#[cfg(test)]
mod collect_tests {
    use super::*;
    use crate::adapter::ContainerFilter;
    use crate::mock::{MockAdapter, mock_container};

    #[tokio::test]
    async fn collects_from_mock_container() {
        let adapter: Arc<dyn RuntimeAdapter> = Arc::new(MockAdapter::demo());
        let containers = adapter
            .list_containers(&ContainerFilter::all())
            .await
            .unwrap();
        let now = Timestamp::from_ymd_hms(2026, 10, 30, 12, 0, 0).unwrap();
        let reports = collect_all(&adapter, &containers, now).await;
        assert_eq!(reports.len(), 3, "one report per running container");
        let report = &reports[0];
        assert!(report.failed_sources.is_empty());
        assert!(report.unparsed_sources.is_empty());
        let blocked: Vec<_> = report
            .entries
            .iter()
            .filter(|e| e.status == NetworkStatus::Blocked)
            .map(|e| e.destination.as_str())
            .collect();
        assert_eq!(
            blocked,
            vec!["example.com", "evil.example", "telemetry.example"]
        );
    }

    #[tokio::test]
    async fn one_exec_per_container_and_denied_files_count_as_failed() {
        let mock = MockAdapter::empty();
        let mut c = mock_container("odd", 1, "running", "abc");
        c.network_logs.remove(&NetworkSource::Firewall);
        c.unreadable_network_logs.push(NetworkSource::Dns);
        mock.add(c);
        let adapter: Arc<dyn RuntimeAdapter> = Arc::new(mock.clone());
        let containers = adapter
            .list_containers(&ContainerFilter::all())
            .await
            .unwrap();
        let report = collect(&adapter, &containers[0], Timestamp::now()).await;
        assert_eq!(mock.exec_log().len(), 1, "one exec for all three logs");
        assert_eq!(report.failed_sources, vec![NetworkSource::Dns]);
        assert!(
            report.unparsed_sources.is_empty(),
            "a missing file is not a failure"
        );
        assert!(
            report
                .entries
                .iter()
                .any(|e| e.destination == "evil.example")
        );
    }

    #[tokio::test]
    async fn flags_unparsed_sources() {
        let adapter = MockAdapter::empty();
        let mut c = mock_container("odd", 1, "running", "abc");
        c.network_logs.insert(
            NetworkSource::ProxyAccess,
            "totally new format v99\n".into(),
        );
        c.network_logs.insert(
            NetworkSource::Firewall,
            "No blocked requests recorded.\n".into(),
        );
        adapter.add(c);
        let adapter: Arc<dyn RuntimeAdapter> = Arc::new(adapter);
        let containers = adapter
            .list_containers(&ContainerFilter::all())
            .await
            .unwrap();
        let report = collect(&adapter, &containers[0], Timestamp::now()).await;
        assert_eq!(report.unparsed_sources, vec![NetworkSource::ProxyAccess]);
    }
}
