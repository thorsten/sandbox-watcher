# Changelog

All notable changes to Sandbox Watcher. Generated from
[Conventional Commits](https://www.conventionalcommits.org/) by `scripts/changelog.mjs`.

## 0.13.1 (2026-12-27)

### Features

- **site:** show the Homebrew install and redesign the page ([35361cf](https://github.com/thorsten/sandbox-watcher/commit/35361cf2c2e7c7cfe34ceed4895fa41c2a87a841))

### Documentation

- drop the hint for unsigned macOS releases ([c12409b](https://github.com/thorsten/sandbox-watcher/commit/c12409b0cc71c1af1157422ca2fd703a0671ee12))

### Build

- **deps:** ignore RUSTSEC-2026-0724 until Tauri plugins move to zbus 6 ([55f276e](https://github.com/thorsten/sandbox-watcher/commit/55f276e60986cef7e62913a976b8ffe902cd92b2))
- **deps:** update npm and cargo dependencies ([2735590](https://github.com/thorsten/sandbox-watcher/commit/2735590107818977473fc0e0ef50ed53b786ce4f))
- bump the npm-minor group across 1 directory with 8 updates ([a10cd55](https://github.com/thorsten/sandbox-watcher/commit/a10cd559ac431406b003faa1f99790632ca0e771))
- bump the cargo-minor group across 1 directory with 4 updates ([2147f93](https://github.com/thorsten/sandbox-watcher/commit/2147f93338494472686bd5dabdc513da63677b37))
- bump serde from 1.0.229 to 1.0.230 in the cargo-minor group ([108df9a](https://github.com/thorsten/sandbox-watcher/commit/108df9a0ffb6f6b971ae30cefee3acdec80fdfea))
- bump the npm-minor group with 4 updates ([c6070e8](https://github.com/thorsten/sandbox-watcher/commit/c6070e8df64669e0fdf6e2bbe6303bfb219c2315))
- **deps:** update serde_json to 1.0.157 ([0a26beb](https://github.com/thorsten/sandbox-watcher/commit/0a26beb109268d17d7dc7ddcbc09fe9560213c91))

### CI

- bump the actions group with 2 updates ([8342d0d](https://github.com/thorsten/sandbox-watcher/commit/8342d0dd87b9ff74e6225f763697862bca80e915))
- re-pin dtolnay/rust-toolchain to the current stable tip ([74e408a](https://github.com/thorsten/sandbox-watcher/commit/74e408abaeaa8c43c25dfc95c9564a715d1f6e12))
- bump actions/setup-node from 7.1.0 to 7.2.0 in the actions group ([87af462](https://github.com/thorsten/sandbox-watcher/commit/87af462fdff91418f72f60bee1fe8022822f8287))
- **release:** rename the tauri-action input to uploadUpdaterJson ([47bc310](https://github.com/thorsten/sandbox-watcher/commit/47bc3106adab1e7ae199721ecdace6af23065c23))

### Chores

- **core:** bump tested sandbox version to 0.77.0 ([c01f949](https://github.com/thorsten/sandbox-watcher/commit/c01f9492b0f101237cd204e3b8bf0936b2423c12))
- **deps:** update pnpm to v12 ([be9fc29](https://github.com/thorsten/sandbox-watcher/commit/be9fc29d04a8213b848ad6b258b4012768774f26))
- **deps:** record audit exceptions for picomatch and chrono ([d7a5296](https://github.com/thorsten/sandbox-watcher/commit/d7a5296222b35e5df87fed1cc6546f658c6da0aa))

## 0.13.0 (2026-12-06)

### Features

- **release:** install on macOS with Homebrew ([82a3b82](https://github.com/thorsten/sandbox-watcher/commit/82a3b82eea92b23f38e0eeae4b93e62a4585ec71))

### Chores

- **release:** v0.13.0 ([3ba6c3c](https://github.com/thorsten/sandbox-watcher/commit/3ba6c3cc6d9d6bfe3c775f984e0cfd7143e210e7))

**Full changelog:** [v0.12.0...v0.13.0](https://github.com/thorsten/sandbox-watcher/compare/v0.12.0...v0.13.0)

## 0.12.0 (2026-12-06)

### Features

- **core:** prefer sandbox status --json for readiness and sessions ([d22f3a9](https://github.com/thorsten/sandbox-watcher/commit/d22f3a9effa66b3f0c805a978524368f89189234))

### Fixes

- **core:** read the ready marker of sandbox 0.75.0 and later ([45af6f1](https://github.com/thorsten/sandbox-watcher/commit/45af6f16b71166445c7630bd29ee2f9a3498a5a1))

### Build

- **deps:** update pin-project-lite to 0.2.19 ([8a3fb9b](https://github.com/thorsten/sandbox-watcher/commit/8a3fb9b9af06d58eec1fd0075051b970f07f3fbb))

### Chores

- **release:** v0.12.0 ([10b3304](https://github.com/thorsten/sandbox-watcher/commit/10b330489316d298764b8689d82079b9ef83137c))

**Full changelog:** [v0.11.1...v0.12.0](https://github.com/thorsten/sandbox-watcher/compare/v0.11.1...v0.12.0)

## 0.11.1 (2026-11-30)

### Features

- **app:** history view as a card with the settings close button ([057e6eb](https://github.com/thorsten/sandbox-watcher/commit/057e6eb8c433506991cd0769c3fec1078b59de92))

### Fixes

- **core:** pin the Docker Engine API version to 1.44 ([cd1bea0](https://github.com/thorsten/sandbox-watcher/commit/cd1bea03a2acf1bf2681f124e8e9899a8d1fea98))
- **core:** use Timestamp in the Apple container stats ([c4be602](https://github.com/thorsten/sandbox-watcher/commit/c4be602fd738c85a0eb43311e11eee2e81e070c8))

### Refactoring

- **core:** replace chrono with a Timestamp type on the time crate ([d842f96](https://github.com/thorsten/sandbox-watcher/commit/d842f9636e9eee2dc64dec5527174e1633558937))

### Documentation

- note that the project is built with Claude Code ([a2b1296](https://github.com/thorsten/sandbox-watcher/commit/a2b12967b123dc2a4c946723742fc036551b9cd4))

### Build

- update npm and cargo dependencies ([3853e3a](https://github.com/thorsten/sandbox-watcher/commit/3853e3a6e7bba840b6725c5193a83ace108e5bce))

### CI

- bump sbom-action, cargo-deny-action and rust-toolchain pins ([c3e6c74](https://github.com/thorsten/sandbox-watcher/commit/c3e6c740108e816ceb6cf2f0e5f92680108b04cb))

### Chores

- **release:** v0.11.1 ([548d8ba](https://github.com/thorsten/sandbox-watcher/commit/548d8ba32f4a389435b1acf2e9a8dfb28ae38675))
- **core:** bump tested sandbox version to 0.74.0 ([dea5534](https://github.com/thorsten/sandbox-watcher/commit/dea55346c58d951d1470693fe53640aaf3d6c986))

**Full changelog:** [v0.11.0...v0.11.1](https://github.com/thorsten/sandbox-watcher/compare/v0.11.0...v0.11.1)

## 0.11.0 (2026-11-16)

### Features

- **core:** resource usage for Apple container ([54ee411](https://github.com/thorsten/sandbox-watcher/commit/54ee4112dc5e487036884b5cb6e24b22139960b3))

### CI

- re-pin dtolnay/rust-toolchain to the current stable tip ([20b8b73](https://github.com/thorsten/sandbox-watcher/commit/20b8b73de97268ee99b70b179c7cdf485b0422f6))

### Chores

- **release:** v0.11.0 ([a3d6722](https://github.com/thorsten/sandbox-watcher/commit/a3d67222ccff960e1974399302134026a2deedfe))

**Full changelog:** [v0.10.0...v0.11.0](https://github.com/thorsten/sandbox-watcher/compare/v0.10.0...v0.11.0)

## 0.10.0 (2026-11-10)

### Features

- **app:** "Check for Updates…" entry in the application menu ([770d2c0](https://github.com/thorsten/sandbox-watcher/commit/770d2c0bf3facada8d69b57bd66587e87fb3f50f))

### Chores

- **release:** v0.10.0 ([c72ec04](https://github.com/thorsten/sandbox-watcher/commit/c72ec04ef7e61cd683a9246fcca2fa13c4ff4a0f))

**Full changelog:** [v0.9.2...v0.10.0](https://github.com/thorsten/sandbox-watcher/compare/v0.9.2...v0.10.0)

## 0.9.2 (2026-11-09)

### Fixes

- **core:** cut the exec rate per container from 18/s to one per refresh ([6911baf](https://github.com/thorsten/sandbox-watcher/commit/6911bafdd4216e9bbbc0950b60f02b06830857b8))

### CI

- bump pnpm/action-setup from 6.1.0 to 6.1.1 in the actions group ([1b0809c](https://github.com/thorsten/sandbox-watcher/commit/1b0809c6587438230258f7f14baca8d2bafbd85c))

### Chores

- **release:** v0.9.2 ([b2ecbc8](https://github.com/thorsten/sandbox-watcher/commit/b2ecbc89833bc433dcb13d157fa38f136f0f6c00))

**Full changelog:** [v0.9.1...v0.9.2](https://github.com/thorsten/sandbox-watcher/compare/v0.9.1...v0.9.2)

## 0.9.1 (2026-11-04)

### Features

- **i18n:** typed command errors translated in the webview ([3a4864a](https://github.com/thorsten/sandbox-watcher/commit/3a4864a7741bae76bce883af7af01e0ff2aee774))

### Fixes

- **deps:** move async-executor to 1.14.1, 1.14.0 is yanked ([943ce19](https://github.com/thorsten/sandbox-watcher/commit/943ce1937705c9ce8bc34c67ce8837db01f517cb))

### Chores

- **release:** v0.9.1 ([5ce2374](https://github.com/thorsten/sandbox-watcher/commit/5ce2374f9a5f437642fd776d1baff4d51c7540a3))
- **core:** bump tested sandbox version to 0.73.2 ([47b402c](https://github.com/thorsten/sandbox-watcher/commit/47b402c1faba1b809df841dbe2c580b759811c78))

**Full changelog:** [v0.9.0...v0.9.1](https://github.com/thorsten/sandbox-watcher/compare/v0.9.0...v0.9.1)

## 0.9.0 (2026-11-02)

### Features

- **ui:** close the settings with an × button ([b183a4b](https://github.com/thorsten/sandbox-watcher/commit/b183a4b654d1cfa6f6993bf19843308e5eb424f6))
- **ui:** settings as sections with a list on the left ([ee29241](https://github.com/thorsten/sandbox-watcher/commit/ee29241612206e37469848629a37fe212aed0b36))
- **shell:** tray, native menu and notifications in the chosen language ([5711c6c](https://github.com/thorsten/sandbox-watcher/commit/5711c6c8cdc211c896ec5bfef0965ea391485706))
- **ui:** translate the history view and guard against English leftovers ([adeda63](https://github.com/thorsten/sandbox-watcher/commit/adeda630e16bc0c0f3cf965030c3983a9f99f3fe))
- **ui:** translate settings, remote hosts, Docker contexts and diagnostics ([2a7d4f0](https://github.com/thorsten/sandbox-watcher/commit/2a7d4f02c13b986a75f1ce9b1009b77ff810c436))
- **ui:** translate the detail pane, its panels and the allow dialog ([b4c8dfa](https://github.com/thorsten/sandbox-watcher/commit/b4c8dfa0850135887b4f338ecdbbb77453b3e086))
- **ui:** translate the app shell, sidebar, banners and actions ([8982ccd](https://github.com/thorsten/sandbox-watcher/commit/8982ccd54c5d48d2891c50f9311da7686a6c7220))
- **ui:** translation infrastructure and localised format helpers ([da6f592](https://github.com/thorsten/sandbox-watcher/commit/da6f592f0bda8f4b9bb1c30c0674c550a95bf3d2))
- **settings:** language setting resolved on the Rust side ([1450bcf](https://github.com/thorsten/sandbox-watcher/commit/1450bcf129b817d8a832b2b965c6d6974230695e))

### Documentation

- mark the localisation plan as verified on the Mac ([e22ca41](https://github.com/thorsten/sandbox-watcher/commit/e22ca4148ce42c795f6d8f90a7143bed2a22dd5c))
- record the localisation decisions and checks ([dcc20ab](https://github.com/thorsten/sandbox-watcher/commit/dcc20ab37f5c871ec1b521d9a7e200fe66ee1d3b))

### Build

- bump base64 from 0.22.1 to 0.23.1 ([66e3f65](https://github.com/thorsten/sandbox-watcher/commit/66e3f65d81737dd5ca63252df71a1c8600db3208))

### Chores

- **release:** v0.9.0 ([09b0cc4](https://github.com/thorsten/sandbox-watcher/commit/09b0cc4fd9b9c5f21a53c60cba2185616428540f))

**Full changelog:** [v0.8.0...v0.9.0](https://github.com/thorsten/sandbox-watcher/compare/v0.8.0...v0.9.0)

## 0.8.0 (2026-11-01)

### Features

- **ui:** connection diagnostics in Settings ([440be34](https://github.com/thorsten/sandbox-watcher/commit/440be3475568e0a38e3f04b552530899912e4fbd))
- diagnostics commands and contract ([3b7c768](https://github.com/thorsten/sandbox-watcher/commit/3b7c7687ed621e086e411b1daaf54da81d99209c))
- **core:** connection diagnostics report ([ffb08e6](https://github.com/thorsten/sandbox-watcher/commit/ffb08e66ea915b329b2fa1e0ac66381dbec40a82))
- **core:** record every detection probe ([6194ce1](https://github.com/thorsten/sandbox-watcher/commit/6194ce1f0a8074cea9252fc69ad735eb6651b979))
- **ui:** allow list dialog for remote containers ([42f1d7b](https://github.com/thorsten/sandbox-watcher/commit/42f1d7b574e672113ac798284c189aa7da5fae2c))
- allow list for containers on remote hosts ([610d4f1](https://github.com/thorsten/sandbox-watcher/commit/610d4f17a41af0b63c116547db6d9502af0317e9))
- **core:** remote allow list scripts with compare-and-swap ([7724e9c](https://github.com/thorsten/sandbox-watcher/commit/7724e9c3881df2d8e0c84f0dc2afba6df3f38e4a))
- **core:** run commands on a connected remote host ([579a838](https://github.com/thorsten/sandbox-watcher/commit/579a838ee226cd2593f61806798719b2f3aabd63))
- **core:** tcp:// Docker endpoints on remote hosts, config path like sandbox ([6551606](https://github.com/thorsten/sandbox-watcher/commit/6551606e9b886c92af96688c270509a39585ce15))
- **core:** forward tcp:// Docker endpoints over ssh ([2b49bae](https://github.com/thorsten/sandbox-watcher/commit/2b49baed74e2ac7346ecff507a3a99580d82252a))
- **site:** light/dark switch and footer link separators ([0451193](https://github.com/thorsten/sandbox-watcher/commit/0451193500f0c4e7c9612a6813d06ce6ce6046a7))

### Fixes

- **core:** detection trace test tolerates Windows path separators ([75ff4fd](https://github.com/thorsten/sandbox-watcher/commit/75ff4fd613be0b5e61c42c0ddce3f5131f59f00b))
- **core:** bound the forwarded endpoint ping inside the connect budget ([22b2c52](https://github.com/thorsten/sandbox-watcher/commit/22b2c5234ce1a2cb498000f86e2665c705b79ace))
- keep the host alias in the remote allow list conflict message ([83670df](https://github.com/thorsten/sandbox-watcher/commit/83670df8f7e931ffe780daf0c7ea8f4e289abf15))
- name only the binary when a command times out ([d3bd321](https://github.com/thorsten/sandbox-watcher/commit/d3bd321a2279948438bbab93fd8264b1fa501e87))
- hint at TLS when a remote tcp endpoint does not answer ([9ea1364](https://github.com/thorsten/sandbox-watcher/commit/9ea1364a401ee118f123d5bfa020215cb34bc288))
- diagnostics apply the runtime pin like live selection ([785d1fb](https://github.com/thorsten/sandbox-watcher/commit/785d1fb233fc3468385169369eed3c571e4a0bac))
- **ui:** diagnostics copy reports failures, ordering test proves the sort ([71e9969](https://github.com/thorsten/sandbox-watcher/commit/71e99690114d7a980b9a3d3b254b529e65767cae))
- **core:** remote allow list scripts fail without a hash tool, carry paths with spaces ([4e909bb](https://github.com/thorsten/sandbox-watcher/commit/4e909bbcd643f7d95144ea443dec44e797af5444))
- silence dead_code on Watcher::run_on_host until its callers land ([a2e6be5](https://github.com/thorsten/sandbox-watcher/commit/a2e6be5ec1d2b1b3f79fa1fabcb67aef0e4b2353))

### Refactoring

- move the remote allow list edit into sandbox-core ([f1a94db](https://github.com/thorsten/sandbox-watcher/commit/f1a94db2388424fe311609d9e660349c5dd8851c))

### Documentation

- **site:** diagnostics, tcp endpoints and the remote allow list ([a6693c8](https://github.com/thorsten/sandbox-watcher/commit/a6693c8bc33b04350790e3578dea20d5fb8a61fa))
- **site:** the allow list works on remote hosts ([04741ce](https://github.com/thorsten/sandbox-watcher/commit/04741cecb08b87960c8a27e0539bfd4462874f53))
- clarify where the remote allow list edit happens ([fbc6285](https://github.com/thorsten/sandbox-watcher/commit/fbc628508cd34d84ca696c5c346e18123973fda7))
- remote allow list, tcp endpoints and diagnostics ([8823f88](https://github.com/thorsten/sandbox-watcher/commit/8823f888c91e8ebfaab91e6b4cfe40509c8dab73))
- implementation plan for remote allow list, tcp endpoints and diagnostics ([167b5bb](https://github.com/thorsten/sandbox-watcher/commit/167b5bb6da41fce0248537039b542ebe46a60e5b))
- design for remote allow list, TCP contexts and diagnostics ([b8afa46](https://github.com/thorsten/sandbox-watcher/commit/b8afa46695695daeec0cf0e71ee3657414cd07be))
- deb and rpm installs update in-app ([66e6542](https://github.com/thorsten/sandbox-watcher/commit/66e65422f57dc6d69fa8f74e4d47a6d33574064d))
- sandbox status --json --all proposed upstream ([fe5b240](https://github.com/thorsten/sandbox-watcher/commit/fe5b240a1c50950c6a51272b3e7b26d8d0e9e972))
- **site:** cover remote hosts, files, turns, history and cost ([a43deb9](https://github.com/thorsten/sandbox-watcher/commit/a43deb9354a0c781c60dd1f6b358baa4092eb290))

### Tests

- **core:** remote allow list conformance over ssh ([c1404e9](https://github.com/thorsten/sandbox-watcher/commit/c1404e95d2b167074c8f6e881031b7d82192bd9f))

### Build

- **deps:** require @tauri-apps/cli and api 2.12.4 ([2c86fa1](https://github.com/thorsten/sandbox-watcher/commit/2c86fa1b5687c27f0eacd85a9c614eafd6f62f51))

### Chores

- **release:** v0.8.0 ([ece4c0b](https://github.com/thorsten/sandbox-watcher/commit/ece4c0bb09783798efab935008bf029082479001))

**Full changelog:** [v0.7.0...v0.8.0](https://github.com/thorsten/sandbox-watcher/compare/v0.7.0...v0.8.0)

## 0.7.0 (2026-11-01)

### Features

- **ui:** import ssh docker contexts as remote hosts ([1101675](https://github.com/thorsten/sandbox-watcher/commit/1101675774a4272afe58ae95efc98b2f587bc382))
- command to list ssh docker contexts ([0eae6c6](https://github.com/thorsten/sandbox-watcher/commit/0eae6c682f99afb2701147e4e76ea6a759650194))
- **core:** list ssh docker contexts for import ([6723722](https://github.com/thorsten/sandbox-watcher/commit/6723722f74e79aad451f8c00c9133c92a1108ac4))

### Fixes

- **contracts:** sort keys in the shell fixtures ([920fa20](https://github.com/thorsten/sandbox-watcher/commit/920fa209b800621c7b6b5a8fa606dfd304896ae6))
- **ui:** poll resources and history through usePolling ([5ce7734](https://github.com/thorsten/sandbox-watcher/commit/5ce7734f27933e62f6048a0d1d43c46fa4871911))
- **core:** allow list test tolerates the Windows lock file ([f72193f](https://github.com/thorsten/sandbox-watcher/commit/f72193fea49a4f64ab666a00b91ebc40f2e9a1b0))
- **ui:** poll activity and logs one request at a time ([ffea201](https://github.com/thorsten/sandbox-watcher/commit/ffea2012740d18d313aa460b1eddfe6dc248362a))
- **core:** attribute transcripts to sessions and read them incrementally ([fa345c8](https://github.com/thorsten/sandbox-watcher/commit/fa345c88c9fdb536963de13beb25163a3276dd97))
- **core:** harden the allow list write ([95cff8f](https://github.com/thorsten/sandbox-watcher/commit/95cff8fcf1b418b8781b8fb9cf21f41b06894ec3))
- **ui:** show the ssh config entry and report copy result ([4d14d0d](https://github.com/thorsten/sandbox-watcher/commit/4d14d0d98aa7b846eb7607c8115155b2f768bdce))
- **core:** no ssh config snippet for endpoints with whitespace ([e72f1a4](https://github.com/thorsten/sandbox-watcher/commit/e72f1a4661ffbc8b3870a402d0c9bbf70a864381))
- **core:** keep demo contexts above the mock tests ([a1717eb](https://github.com/thorsten/sandbox-watcher/commit/a1717eb0acb1a4624b0f58152bf304578309ac38))

### Documentation

- importing ssh docker contexts ([003d584](https://github.com/thorsten/sandbox-watcher/commit/003d584c03508b16b506f565ed11fd89be2846e7))
- implementation plan for importing ssh docker contexts ([0050fb0](https://github.com/thorsten/sandbox-watcher/commit/0050fb0787a28370c06ecab7a4c9ef3c7ec61983))
- design for importing ssh docker contexts ([446bc1c](https://github.com/thorsten/sandbox-watcher/commit/446bc1c350ee12cba923109be214b2ae95e974b2))
- mark remote hosts shipped, plan 0.7.0 follow-ups ([e1d7473](https://github.com/thorsten/sandbox-watcher/commit/e1d7473837fb2ea2166ceb8dd7ba57e55d776d39))
- **site:** link the security policy in the footer ([50f4f6e](https://github.com/thorsten/sandbox-watcher/commit/50f4f6e563e0458509c06a13510be37fe047194f))
- add code of conduct, contributing guide and security policy ([e3f3d47](https://github.com/thorsten/sandbox-watcher/commit/e3f3d47b6d783f81747599aec7282dc130f91ee1))

### Build

- **deps:** upgrade TypeScript to 7.0.2 ([1dd33b1](https://github.com/thorsten/sandbox-watcher/commit/1dd33b13f3060301f2cbeca4cbac62666e2b9358))
- bump @types/node from 24.19.2 to 26.6.6 ([635354f](https://github.com/thorsten/sandbox-watcher/commit/635354fb1569969329bf496d396b26a8c2e5c0ab))

### CI

- bump the actions group across 1 directory with 8 updates ([b711a22](https://github.com/thorsten/sandbox-watcher/commit/b711a22bbd06bfd546e77218ecdfcbbb516edb31))
- check out text files with LF on every platform ([7d0ebf7](https://github.com/thorsten/sandbox-watcher/commit/7d0ebf7ef98ba5c09a1c101c50ea087dc2d5705e))
- add contract, audit, pin and performance checks ([6c56c4d](https://github.com/thorsten/sandbox-watcher/commit/6c56c4dd102b737367f65e05730bf078aee0d04f))
- generate a cyclonedx sbom on every build and release ([40cf99b](https://github.com/thorsten/sandbox-watcher/commit/40cf99b68b946786b204dbdecfd183bc46f75185))

### Chores

- **release:** v0.7.0 ([8bbc81c](https://github.com/thorsten/sandbox-watcher/commit/8bbc81ca4d81b466f797233c22dd4bd47b3b4d4e))

**Full changelog:** [v0.6.0...v0.7.0](https://github.com/thorsten/sandbox-watcher/compare/v0.6.0...v0.7.0)

## 0.6.0 (2026-10-31)

### Features

- **ui:** remote host badges, filter, settings and mock host ([c6816fc](https://github.com/thorsten/sandbox-watcher/commit/c6816fc8605a462d7c1d1570f63ba65af1a7a629))
- connect to remote hosts from settings ([7926c8e](https://github.com/thorsten/sandbox-watcher/commit/7926c8e6c5cd31fd1fb0845a24cb3bbd300a6c9a))
- **core:** detect runtimes on remote hosts ([5ac946d](https://github.com/thorsten/sandbox-watcher/commit/5ac946d4375f589611de0e193b80a4a0f47643fc))
- **core:** ssh master sessions with socket forwarding ([2cdc265](https://github.com/thorsten/sandbox-watcher/commit/2cdc265bb5a5c3b39eeee8193699b80ea0a9cf98))
- **core:** host identity and container keys ([15b925c](https://github.com/thorsten/sandbox-watcher/commit/15b925cb4cd5380f1eadfca48a1e62a55548e463))

### Fixes

- **ui:** show greyed containers as unreachable and name remote runtimes ([34f4060](https://github.com/thorsten/sandbox-watcher/commit/34f4060d3710edf0d6d0f7848646f10522f832fc))
- **core:** retry a failed remote runtime after the host backoff ([7b7d668](https://github.com/thorsten/sandbox-watcher/commit/7b7d668a4009661970c50b373b553df4620a58d9))
- bound remote round trips after the overview ([e9d5939](https://github.com/thorsten/sandbox-watcher/commit/e9d593989e33d8e95b5f4415ff852ddf8d68d59f))
- **core:** harden ssh options and report failed remote probes ([62ac148](https://github.com/thorsten/sandbox-watcher/commit/62ac1483653f59a5be6c75df4c4b0b5eb066b566))
- **ui:** keep host filter reachable and skip greyed sessions in counts ([ad30011](https://github.com/thorsten/sandbox-watcher/commit/ad30011036d9bd33e90da22113159f9726fb9085))
- **core:** keep history and shutdown correct for unreachable hosts ([5261b2f](https://github.com/thorsten/sandbox-watcher/commit/5261b2f2361f605a113092980f4e0b975c56a4d9))
- **core:** drain ssh master stderr and validate forwards ([575b578](https://github.com/thorsten/sandbox-watcher/commit/575b578de0457225d22cd23ffa5063a04c6c12f5))

### Refactoring

- **core:** run runtime CLIs through a CommandRunner ([6cceec6](https://github.com/thorsten/sandbox-watcher/commit/6cceec6084a6aa4f88dc3fb44ecb76e77fa1f8ef))
- address containers by container key ([ee1b650](https://github.com/thorsten/sandbox-watcher/commit/ee1b650493f25b89e682b570fc49728391db0bc3))
- stop all covers every host ([bf7d551](https://github.com/thorsten/sandbox-watcher/commit/bf7d551721073696f70459998d24ba00070e0954))
- **core:** carry host and container key through the overview ([49f44f1](https://github.com/thorsten/sandbox-watcher/commit/49f44f166ef904e455b768b09a499661eaa6fa6b))

### Documentation

- implementation plan for remote hosts ([88d8372](https://github.com/thorsten/sandbox-watcher/commit/88d8372e12616032fadbc8f267465240bcd9c079))
- design for remote hosts over SSH ([0f275b4](https://github.com/thorsten/sandbox-watcher/commit/0f275b472f1a7dc78faa1cf015d0ce720cae4f36))
- mark Apple container and fresh-machine checks as verified ([f6592d1](https://github.com/thorsten/sandbox-watcher/commit/f6592d168b8b351109a212c6869c38b915abf874))

### Tests

- run conformance over SSH in CI; document remote hosts ([d8db92f](https://github.com/thorsten/sandbox-watcher/commit/d8db92f5283a94ea04e47fd0e123a7b78dc4d0fd))

### CI

- restart test containers before the ssh conformance runs ([584039e](https://github.com/thorsten/sandbox-watcher/commit/584039e5a2efc5a43f3ccac176505330ce4a1c08))
- run the shell unit tests; mark remote hosts in progress ([2db7ea5](https://github.com/thorsten/sandbox-watcher/commit/2db7ea585510e9037ea5240de0f27aecce927feb))
- weekly check of the sandbox files the watcher depends on ([ad25800](https://github.com/thorsten/sandbox-watcher/commit/ad25800e1811be238fedba9818c20ea7d660cc39))

### Chores

- **release:** v0.6.0 ([0652349](https://github.com/thorsten/sandbox-watcher/commit/0652349b90c9ecad2f425d07be35c33eec84d411))

**Full changelog:** [v0.5.0...v0.6.0](https://github.com/thorsten/sandbox-watcher/compare/v0.5.0...v0.6.0)

## 0.5.0 (2026-10-31)

### Features

- **core:** prices for Claude 5 models and current Opus 4.x ([bc32e9b](https://github.com/thorsten/sandbox-watcher/commit/bc32e9bf7871b78b0fedfdf05108ed0a5b329b7e))
- turn-level detail per agent session ([38f855a](https://github.com/thorsten/sandbox-watcher/commit/38f855a64abba07e91dd716152575b4e2be2aef3))

### Fixes

- find runtimes when started from Finder or the Dock ([0d9cd9f](https://github.com/thorsten/sandbox-watcher/commit/0d9cd9f66a58d1edebfe8536c174f25ed6ae5b9e))
- **core:** count Claude Code tokens once per API message ([84083c7](https://github.com/thorsten/sandbox-watcher/commit/84083c7352e7abfd1815fbe4841a2838d2f26798))

### Documentation

- mention the update check in the README privacy section ([61505e6](https://github.com/thorsten/sandbox-watcher/commit/61505e62c6180c69c70f3ec1e54494d287e8e2f4))
- macOS builds are signed and notarised ([d1df000](https://github.com/thorsten/sandbox-watcher/commit/d1df0005a2e221ee608b578ffdbd1194fe41e6af))
- add troubleshooting guide ([b10f3c7](https://github.com/thorsten/sandbox-watcher/commit/b10f3c752efc26ceceac7fd5b028113d3cc4bbec))
- **site:** fill in address in privacy policy ([024f5a7](https://github.com/thorsten/sandbox-watcher/commit/024f5a779012639b121120aa4d5e4274fb388056))
- **site:** add imprint and privacy policy pages ([d5dd82c](https://github.com/thorsten/sandbox-watcher/commit/d5dd82c8b7aa4e110c5d0c9c097af1b944fe86cc))

### CI

- **release:** sign and notarise macOS builds when Apple secrets exist ([f2653aa](https://github.com/thorsten/sandbox-watcher/commit/f2653aadc6be5e0f9692a409ef599dcacab9eea0))

### Chores

- **release:** v0.5.0 ([6a59d7e](https://github.com/thorsten/sandbox-watcher/commit/6a59d7eab17ac03f09419b6eb91bf46bb1ee7075))
- ignore signing certificates and keys ([c84f4e1](https://github.com/thorsten/sandbox-watcher/commit/c84f4e152966cf3cf90686744778620c5f4e15c7))
- **release:** bump the README status line with the version ([4c5d78a](https://github.com/thorsten/sandbox-watcher/commit/4c5d78a17228ea869819e5b22ff99aff1e3ac389))
- ignore personal Claude Code settings ([9260382](https://github.com/thorsten/sandbox-watcher/commit/92603829fd96a550fbfe018da7865911c1c4f1d9))
- add .editorconfig with spaces-only indentation ([86184c0](https://github.com/thorsten/sandbox-watcher/commit/86184c0e3dc4153486b2ef032864aabbbe233137))

**Full changelog:** [v0.4.0...v0.5.0](https://github.com/thorsten/sandbox-watcher/compare/v0.4.0...v0.5.0)

## 0.4.0 (2026-10-30)

### Features

- show touched files and open them in your editor ([9da680b](https://github.com/thorsten/sandbox-watcher/commit/9da680bda037f20be208204d39b6a811ef3b22bc))
- **core:** files per agent session and editor launching ([27150f5](https://github.com/thorsten/sandbox-watcher/commit/27150f5aebe01dce047a8ac9edc92aec27fbffee))

### Chores

- **release:** v0.4.0 ([b761ce0](https://github.com/thorsten/sandbox-watcher/commit/b761ce02b2e65d9823cca9ccdba869705101b096))

**Full changelog:** [v0.3.0...v0.4.0](https://github.com/thorsten/sandbox-watcher/compare/v0.3.0...v0.4.0)

## 0.3.0 (2026-10-30)

### Features

- self-update from GitHub Releases ([2267c8e](https://github.com/thorsten/sandbox-watcher/commit/2267c8ea4d8bda026b8d81cc2da55e02cf6f83c8))

### Tests

- **ui:** cover every component and helper with Vitest ([45266bb](https://github.com/thorsten/sandbox-watcher/commit/45266bbe0b5a6e70025271cee420dca7f99f133e))

### Chores

- **release:** v0.3.0 ([5c81601](https://github.com/thorsten/sandbox-watcher/commit/5c8160132dba98c0ad85e02cd7c71f635fa8f94d))
- pin pnpm 11.22.0 and stop the release script from reinstalling ([33d0e35](https://github.com/thorsten/sandbox-watcher/commit/33d0e3578305e10d4c1d2d81bf8b944c3bd67d85))

**Full changelog:** [v0.2.0...v0.3.0](https://github.com/thorsten/sandbox-watcher/compare/v0.2.0...v0.3.0)

## 0.2.0 (2026-10-30)

### Features

- show the product name and copyright in About and on the site ([4b0f6e7](https://github.com/thorsten/sandbox-watcher/commit/4b0f6e7393ad72b70415d4e4c7b497d8ea85cc74))
- history view, allow-list triage and cost figures in the app ([0916ce2](https://github.com/thorsten/sandbox-watcher/commit/0916ce255a6141be73ce78aa7e03edd88276e69c))
- **core:** token usage, session history and allow-list editing ([5e3012b](https://github.com/thorsten/sandbox-watcher/commit/5e3012b5bc319b6390a80607b94b58baa329e1ee))
- **scripts:** render unreleased commits under the pending version ([b9d98c0](https://github.com/thorsten/sandbox-watcher/commit/b9d98c037a5a2369bd863d91881562b72465e959))
- pick a project in the tray to select it in the window ([ae8010a](https://github.com/thorsten/sandbox-watcher/commit/ae8010aed8b4e5b2581130bf159166002f28793a))
- generate the changelog and release notes from commits ([c8dbdd3](https://github.com/thorsten/sandbox-watcher/commit/c8dbdd3661bd5f50b11d67703abe6b8e2c7e7363))

### Fixes

- **scripts:** format the changelog before the release commit ([f74d01e](https://github.com/thorsten/sandbox-watcher/commit/f74d01e8e38957d5cdfde8a9d0243aa2dc46e055))
- name app menu items and the site footer after the product ([e80d90f](https://github.com/thorsten/sandbox-watcher/commit/e80d90f0ec635c67c4ff827027f51868f948879d))
- **ui:** space the live badge from the duration in the history table ([92b046c](https://github.com/thorsten/sandbox-watcher/commit/92b046ce519822696fff06283f564ff6ca3e8883))

### CI

- build macOS bundles for Apple silicon only ([18569e1](https://github.com/thorsten/sandbox-watcher/commit/18569e1af153d28fc5ea33309ff592cafab15afb))
- build the Intel macOS bundle on Apple silicon and add a release script ([49522df](https://github.com/thorsten/sandbox-watcher/commit/49522df318a6012ce2f60fb477f089db7da9563f))

### Chores

- **release:** v0.2.0 ([b2efe21](https://github.com/thorsten/sandbox-watcher/commit/b2efe218d2e851e5cd06747a55be60edaf7d6181))

**Full changelog:** [v0.1.0...v0.2.0](https://github.com/thorsten/sandbox-watcher/compare/v0.1.0...v0.2.0)

## 0.1.0 (2026-10-30)

### Features

- pick a project in the tray to select it in the window ([6adc012](https://github.com/thorsten/sandbox-watcher/commit/6adc01222c3126438bbdcc3885b724cf7537c154))
- generate the changelog and release notes from commits ([2d3fbd0](https://github.com/thorsten/sandbox-watcher/commit/2d3fbd0cf17a69194d062e689d065eee43878292))
- **site:** redesign the landing page ([3f1ce79](https://github.com/thorsten/sandbox-watcher/commit/3f1ce79ffe89bf5c673e18ccd29385adf96f24d1))
- activity timelines for Codex, Pi and OpenCode ([b883800](https://github.com/thorsten/sandbox-watcher/commit/b883800bb315e3f4306be08aaad2ebdea3ee3460))
- **ui:** master-detail layout with an Activity view ([6a44bc7](https://github.com/thorsten/sandbox-watcher/commit/6a44bc70ca65c9f381ad0a097d7bd937f89517f7))
- **core:** look inside a sandbox: processes, Claude Code transcript, git changes ([e67592e](https://github.com/thorsten/sandbox-watcher/commit/e67592ea64410997bb4bb17e0456ac40a8068d68))
- branded About panel and app menu with bundle metadata ([9ecb3c0](https://github.com/thorsten/sandbox-watcher/commit/9ecb3c06d87110c62072d35032e893f7b6bd0f7f))
- tray icon, notifications and a settings panel ([90e036a](https://github.com/thorsten/sandbox-watcher/commit/90e036a8481c93c18c0a51ffbd33744412b8d953))
- **core:** settings model and snapshot-based notification engine ([45bbc09](https://github.com/thorsten/sandbox-watcher/commit/45bbc093f925375a5c86b39e7245ceb62dfe16f7))
- open iTerm2 when installed and verify the terminal actually opened ([3816483](https://github.com/thorsten/sandbox-watcher/commit/381648392acf98f8963dfcd15dac957b696fe9b0))
- stop, open and copy actions per container and stop all ([78de1f1](https://github.com/thorsten/sandbox-watcher/commit/78de1f1280318eb4747ca214127d0eb15e4b99bf))
- support Podman and Apple container, show several runtimes at once ([e6f2659](https://github.com/thorsten/sandbox-watcher/commit/e6f265959ed80a97a0f86c1d80db0e08d5e587e6))
- add resources, logs and mounts per container ([e2bc5ed](https://github.com/thorsten/sandbox-watcher/commit/e2bc5edefe8867f39fd8eb8507998a07b2919156))
- add logo and regenerate app icons ([305b93a](https://github.com/thorsten/sandbox-watcher/commit/305b93aec094a85b8694972f27561f920071661e))
- show blocked and allowed network destinations per container ([c76cde9](https://github.com/thorsten/sandbox-watcher/commit/c76cde9900d01e906ffac14aa5c9218b7b0caac2))
- show sessions per container and refresh on runtime events ([d92794e](https://github.com/thorsten/sandbox-watcher/commit/d92794ea6d45eff46ea085ebc133967c95595c53))
- **core:** add Docker adapter and live runtime resolution ([c7d405e](https://github.com/thorsten/sandbox-watcher/commit/c7d405efee8701bcf876a9a0d99bdbf1b5a4cb93))
- scaffold Tauri app, Rust core crate, web UI and CI ([922911a](https://github.com/thorsten/sandbox-watcher/commit/922911a2b39f7c1b6a081621e3c710fe55c74760))

### Fixes

- **site:** avoid a 404 in the console before the first release ([b7d4413](https://github.com/thorsten/sandbox-watcher/commit/b7d44138c7cd9fb18db1ec539420adc942fe5d23))
- **core:** send the key-only label filter to Docker only ([f66726f](https://github.com/thorsten/sandbox-watcher/commit/f66726f010050ada5ef0dc9ad380c0e3ab4c58ce))
- **core:** never miss container events emitted before the stream is polled ([66de7ff](https://github.com/thorsten/sandbox-watcher/commit/66de7ff62d85c91a445c324a5fe6f28b8352a3fd))
- **core:** find the project mount the way sandbox mounts it ([2c2bb53](https://github.com/thorsten/sandbox-watcher/commit/2c2bb53d5c3bbc8e0484b0141d23e877009d0ffe))
- **core:** poll when a runtime has no event backend, accept Podman event names ([76963ca](https://github.com/thorsten/sandbox-watcher/commit/76963ca3eebfebed20e3a5f17956325c6066eab6))
- **ui:** write to the clipboard once per copy action ([8876501](https://github.com/thorsten/sandbox-watcher/commit/88765014a52bfd3b9b7131940beb5703603e3dc1))
- **core:** expose the cached adapter on LiveRuntime ([315883b](https://github.com/thorsten/sandbox-watcher/commit/315883b79e65a10ca68226cd1186be4b00aa0c7f))
- **core:** gate unix socket connection so the crate builds on Windows ([bcc08b4](https://github.com/thorsten/sandbox-watcher/commit/bcc08b43a9beaf8c7660fdf9ca34d01ec80ec364))

### Documentation

- add AGENTS.md with rules, commands and verification expectations ([10dd283](https://github.com/thorsten/sandbox-watcher/commit/10dd283bf5bd235249944c26de09e63eb7ba58f1))
- add milestone plan for Sandbox Watcher ([296512b](https://github.com/thorsten/sandbox-watcher/commit/296512b263dbf04d7229ee5616b3f077a1b93bc1))

### Tests

- **core:** make event forwarding test independent of task timing ([1601f99](https://github.com/thorsten/sandbox-watcher/commit/1601f990de1e98aaf924d9cb7543d33fb5c7f16a))

### Build

- install native binaries for macOS, Linux and Windows ([8e01cb8](https://github.com/thorsten/sandbox-watcher/commit/8e01cb85424c0a1feee0d2fecfb50dcf9c04fc15))
- replace Biome with oxlint and oxfmt, add MIT license ([cb46c38](https://github.com/thorsten/sandbox-watcher/commit/cb46c3836e07c4d94b17f1306d7443859cc7fd30))

### CI

- let the Pages workflow enable Pages on first run ([807412a](https://github.com/thorsten/sandbox-watcher/commit/807412a4d5dc857c358b1b81a646796f7f70709c))
- dump Bodman compat API responses when the conformance test fails ([293cdaf](https://github.com/thorsten/sandbox-watcher/commit/293cdafdbcfb7ed293d77a1fd68573c9b8c231a3))
- publish releases for all platforms and deploy a GitHub Pages site ([69f829d](https://github.com/thorsten/sandbox-watcher/commit/69f829dfa955f972ab47b274ca8a0403a3bb062f))
- run Docker conformance test and build installers with tauri-action ([0708724](https://github.com/thorsten/sandbox-watcher/commit/07087240bd2b980d8180a9ee4f1344b5e2a9a6a2))

### Chores

- keep version at 0.1.0 until the first release is cut ([167cca6](https://github.com/thorsten/sandbox-watcher/commit/167cca69c0e1b0205e07327ff24f3f5f59490259))
- **release:** version 1.0.0 ([6c16d43](https://github.com/thorsten/sandbox-watcher/commit/6c16d4327a1ff14a58dff3384fd3fcab8c97da5a))
- add commitlint and husky hooks ([795d07a](https://github.com/thorsten/sandbox-watcher/commit/795d07a6d495dec57e56d6207e64cd9e94b1f7f9))
