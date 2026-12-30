# The archive with the program `freenet`, as the Freenet project released it. To update it, take the version and the four sums
# from the release's SHA256SUMS.txt (`nix hash convert --hash-algo sha256 --to sri <sum>`), change VERSION in
# rust-lib/core/src/lib.rs and the source link in README.md, and run tests/live.sh.
{ pkgs }:
let
  version = "1.0.2";
  builds = {
    x86_64-linux = { name = "x86_64-unknown-linux-musl"; hash = "sha256-1GNrs2nxkn/FuopuU4mveX6gIpgByRxZj5XNWIYfWVw="; };
    aarch64-linux = { name = "aarch64-unknown-linux-musl"; hash = "sha256-jKsS7fxU3CBs4i/SYa7usJPhp9BFAOkCYWjAQobBE34="; };
    x86_64-darwin = { name = "x86_64-apple-darwin"; hash = "sha256-dkRQg7VHDzFkV4D7PZuJHhZ/AHk1Ta2jhlYTPhafRfc="; };
    aarch64-darwin = { name = "aarch64-apple-darwin"; hash = "sha256-rSreYRyTXakkcSST45plKPeMrX7OM22h0/tkVTZsdQ0="; };
  };
  build = builds.${pkgs.stdenv.hostPlatform.system};
in
pkgs.fetchurl {
  url = "https://github.com/freenet/freenet-core/releases/download/v${version}/freenet-${build.name}.tar.gz";
  inherit (build) hash;
}
