#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat <<'USAGE'
Usage: ./install.sh --sha256 HASH (--version VERSION | --archive FILE) [--prefix DIRECTORY] [--force]

Install a verified Linux release binary. The default prefix is $HOME/.local;
the binary is installed in PREFIX/bin. Supply the SHA-256 from a trusted source.
USAGE
}

version= archive= checksum= prefix="${HOME:?HOME must be set}/.local" force=0
while (($#)); do
    case "$1" in
        --version|--archive|--sha256|--prefix)
            (($# >= 2)) || { echo "Missing value for $1" >&2; exit 2; }
            case "$1" in
                --version) version=$2 ;;
                --archive) archive=$2 ;;
                --sha256) checksum=$2 ;;
                --prefix) prefix=$2 ;;
            esac
            shift 2 ;;
        --force) force=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "Unknown option: $1" >&2; usage >&2; exit 2 ;;
    esac
done
[[ $checksum =~ ^[[:xdigit:]]{64}$ ]] || { echo 'A 64-character SHA-256 is required.' >&2; exit 2; }
[[ -n $prefix ]] || { echo 'The installation prefix must not be empty.' >&2; exit 2; }
[[ $(uname -s) == Linux ]] || { echo 'Only Linux is supported.' >&2; exit 1; }
case "$(uname -m)" in
    x86_64) target=x86_64-unknown-linux-gnu ;;
    aarch64) target=aarch64-unknown-linux-gnu ;;
    *) echo 'Unsupported CPU architecture.' >&2; exit 1 ;;
esac
if [[ -n $version && -n $archive ]] || [[ -z $version && -z $archive ]]; then
    echo 'Specify exactly one of --version or --archive.' >&2; exit 2
fi
work=$(mktemp -d "${TMPDIR:-/tmp}/dvwrkspc-install.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
if [[ -n $version ]]; then
    [[ $version =~ ^v[0-9][0-9A-Za-z._+-]*$ ]] || { echo 'Version must be a release tag such as v1.2.3.' >&2; exit 2; }
    archive="$work/release.tar.gz"
    url="https://github.com/agusramdan/dvwrkspc/releases/download/${version}/dvwrkspc-${version}-${target}.tar.gz"
    curl --fail --location --silent --show-error --proto '=https' --proto-redir '=https' --tlsv1.2 "$url" --output "$archive"
fi
actual=$(sha256sum -- "$archive")
actual=${actual%% *}
[[ ${actual,,} == ${checksum,,} ]] || { echo 'SHA-256 verification failed.' >&2; exit 1; }
[[ $(tar -tzf "$archive" | awk '$0 == "dvwrkspc" { n++ } END { print n+0 }') == 1 ]] || { echo 'Archive must contain exactly one dvwrkspc entry.' >&2; exit 1; }
entry=$(tar -tvzf "$archive" dvwrkspc)
[[ ${entry:0:1} == - ]] || { echo 'The dvwrkspc archive entry must be a regular file.' >&2; exit 1; }
tar -xOzf "$archive" dvwrkspc > "$work/dvwrkspc"
[[ -s "$work/dvwrkspc" ]] || { echo 'The binary is empty.' >&2; exit 1; }
dest="$prefix/bin/dvwrkspc"
if [[ -e $dest || -L $dest ]]; then
    ((force)) || { echo "Destination exists: $dest (use --force to replace it)." >&2; exit 1; }
    [[ ! -d $dest ]] || { echo 'Destination is a directory.' >&2; exit 1; }
fi
mkdir -p -- "$prefix/bin"
install -m 755 -- "$work/dvwrkspc" "$work/installed"
# A same-directory temporary file permits an atomic replacement without following a destination symlink.
staged=$(mktemp "$prefix/bin/.dvwrkspc.XXXXXXXX")
trap 'rm -rf -- "$work"; rm -f -- "$staged"' EXIT
install -m 755 -- "$work/installed" "$staged"
if ((force)); then
    mv -fT -- "$staged" "$dest"
else
    ln -- "$staged" "$dest" || { echo "Could not create destination: $dest" >&2; exit 1; }
    rm -- "$staged"
fi
printf 'Installed %s\n' "$dest"
