#!/usr/bin/env node
// Print the Homebrew cask for a published release.
//
// The cask lives in the tap, https://github.com/thorsten/homebrew-tap, as
// Casks/sandbox-watcher.rb. It names a version and the SHA-256 of that
// version's macOS .dmg, which only exists once the Release workflow has built
// and notarised the installer; its `cask` job runs this afterwards and pushes
// the output to the tap.
//
//   node scripts/homebrew-cask.mjs 0.12.0 <sha256 of the .dmg> > sandbox-watcher.rb
const [version, sha256] = process.argv.slice(2);
if (!/^\d+\.\d+\.\d+$/.test(version ?? "") || !/^[0-9a-f]{64}$/.test(sha256 ?? "")) {
  console.error("usage: node scripts/homebrew-cask.mjs <x.y.z> <sha256, 64 hex characters>");
  process.exit(2);
}

// `#{version}` below is Ruby's interpolation, resolved by Homebrew.
process.stdout.write(`cask "sandbox-watcher" do
  version "${version}"
  sha256 "${sha256}"

  url "https://github.com/thorsten/sandbox-watcher/releases/download/v#{version}/Sandbox.Watcher_#{version}_aarch64.dmg"
  name "Sandbox Watcher"
  desc "Overview of your running MaibornWolff Sandbox containers"
  homepage "https://thorsten.github.io/sandbox-watcher/"

  livecheck do
    url :url
    strategy :github_latest
  end

  # The app updates itself; Homebrew leaves it alone.
  auto_updates true
  depends_on arch: :arm64
  depends_on macos: :big_sur

  app "Sandbox Watcher.app"

  zap trash: [
    "~/Library/Application Support/info.rinne.sandbox-watcher",
    "~/Library/Caches/info.rinne.sandbox-watcher",
    "~/Library/LaunchAgents/Sandbox Watcher.plist",
    "~/Library/Preferences/info.rinne.sandbox-watcher.plist",
    "~/Library/Saved Application State/info.rinne.sandbox-watcher.savedState",
    "~/Library/WebKit/info.rinne.sandbox-watcher",
  ]
end
`);
