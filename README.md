# nano-rust

nano-rust is a trimmed fork of xnano (https://github.com/mabognar/xnano), a
terminal text editor written in Rust, for PseudoBSD and FreeBSD. The binary is
named `nano-rust`; the `nano` command is an alias file installed by the
package (table row in `commands.d/nano`), and `nano --version` still prints
`nano <version>`.

The upstream commit this fork started from is pinned in `UPSTREAM`.

## Build

psshd is a git submodule (`psshd`, the PS5 runtime). Cargo reads its manifest
even for a host build, so set it up first in every clone or worktree:

    tools/lane-setup.sh
    cargo build --release
    target/release/nano-rust [file ...]

PS5 ELF, through psshd's package kit (`psshd/tools/package-kit/README.md`):

    make PS5_PAYLOAD_SDK=/path/to/ps5-payload-sdk     # -> build/nano-rust.elf
    make PS5_PAYLOAD_SDK=/path/to/ps5-payload-sdk inventory

## Package

`pseudobsd-package.json` is the package's input manifest. With `pseudobsd-pkg` (pseudobsd/pkg;
the psshd kit reads its path from `PSEUDOBSD_PKG=` when it is not on `PATH`), after
`tools/lane-setup.sh`:

    make package                                    # FreeBSD host: build/pkg-freebsd/nano-rust-<version>.pkg
    make package PS5=1 PS5_PAYLOAD_SDK=...          # build/pkg-ps5/nano-rust-<version>.pkg

## License

MIT, upstream's license, kept unchanged in `LICENSE` (Copyright Matthew
Bognar).

A PS5 ELF built against psshd's runtime is a combined work with psshd's
GPL-3 code and is therefore GPL-3 as a whole. For that reason no PS5 ELFs of
nano-rust are published; build it locally.

## Known gaps

- Wide characters (CJK, some emoji) are not handled: column math counts one cell per
  character, with no `unicode-width` support, so lines containing them can misalign.
