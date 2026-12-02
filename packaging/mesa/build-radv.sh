#!/usr/bin/env bash
# Builds RADV, Mesa's Vulkan driver for AMD cards, for the AppImage:
#   packaging/mesa/build-radv.sh <out-dir> [patch...]
# <out-dir> gets lib/libvulkan_radeon.so (RUNPATH $ORIGIN), the libdrm it was
# built against (libdrm.so.2, libdrm_amdgpu.so.1), share/vulkan/icd.d/
# radeon_icd.x86_64.json (library_path relative to the JSON, as the Vulkan
# loader reads it) and share/drirc.d, plus MESA.info. Only RADV: no OpenGL,
# no LLVM (ACO compiles the shaders), the X11 window system only (Proton's
# windows are X11 ones, under gamescope and on the desktop alike).
#
# Built on Ubuntu 22.04 (glibc 2.35), older than SteamOS's, so that the
# driver loads there. Needs: git, gcc/g++, ninja, python3 with meson, mako,
# pyyaml and packaging, pkg-config, flex, bison, patchelf, and the xcb/x11
# development headers (see the workflow).
set -euo pipefail
out="$(mkdir -p "$1" && cd "$1" && pwd)"; shift
patches=()
for p in "$@"; do patches+=("$(cd "$(dirname "$p")" && pwd)/$(basename "$p")"); done
MESA_URL="${MESA_URL:-https://gitlab.freedesktop.org/mesa/mesa.git}"
MESA_TAG="${MESA_TAG:-mesa-26.3.1}"
DRM_URL="${DRM_URL:-https://gitlab.freedesktop.org/mesa/drm.git}"
work="$(mktemp -d)"
# libdrm is built for /usr, where it looks for its data at run time (the
# system's amdgpu.ids, the names of the cards), and staged under drm-root;
# its pkg-config files point the build there.
drm_root="$work/drm-root"
drm_prefix="$drm_root/usr"

# libdrm: the newest 2.4.x, Mesa wants a recent one for amdgpu.
DRM_TAG="${DRM_TAG:-$(git ls-remote --tags "$DRM_URL" 'refs/tags/libdrm-2.4.*' | sed -n 's#.*refs/tags/\(libdrm-2\.4\.[0-9]*\)$#\1#p' | sort -V | tail -n 1)}"
echo "libdrm: $DRM_TAG"
git clone -q --depth 1 -b "$DRM_TAG" "$DRM_URL" "$work/drm"
meson setup "$work/drm/build" "$work/drm" --prefix=/usr --libdir=lib --buildtype=release \
	-Damdgpu=enabled -Dradeon=disabled -Dintel=disabled -Dnouveau=disabled -Dvmwgfx=disabled \
	-Dfreedreno=disabled -Detnaviv=disabled -Dexynos=disabled -Domap=disabled -Dtegra=disabled \
	-Dvc4=disabled -Dman-pages=disabled -Dcairo-tests=disabled -Dvalgrind=disabled -Dtests=false
DESTDIR="$drm_root" ninja -C "$work/drm/build" install >/dev/null
sed -i "s#^prefix=/usr\$#prefix=$drm_prefix#" "$drm_prefix"/lib/pkgconfig/*.pc

# glslang (glslangValidator compiles RADV's meta shaders at build time):
# Ubuntu 22.04's is too old for Mesa 26, so a release of its own.
GLSLANG_TAG="${GLSLANG_TAG:-16.6.0}"
echo "glslang: $GLSLANG_TAG"
git clone -q --depth 1 -b "$GLSLANG_TAG" https://github.com/KhronosGroup/glslang.git "$work/glslang"
cmake -S "$work/glslang" -B "$work/glslang/build" -G Ninja -DCMAKE_BUILD_TYPE=Release \
	-DCMAKE_INSTALL_PREFIX="$work/glslang-inst" -DENABLE_OPT=OFF -DGLSLANG_TESTS=OFF \
	-DENABLE_GLSLANG_BINARIES=ON -DBUILD_EXTERNAL=OFF >/dev/null
ninja -C "$work/glslang/build" install >/dev/null
export PATH="$work/glslang-inst/bin:$PATH"
glslangValidator --version | head -n 1

# Mesa
echo "mesa: $MESA_TAG"
git clone -q --depth 1 -b "$MESA_TAG" "$MESA_URL" "$work/mesa"
for p in ${patches[@]+"${patches[@]}"}; do
	echo "patch: $(basename "$p")"
	git -C "$work/mesa" apply "$p"
done
PKG_CONFIG_PATH="$drm_prefix/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}" \
	meson setup "$work/mesa/build" "$work/mesa" --prefix=/usr --libdir=lib --buildtype=release -Db_ndebug=true \
	-Dvulkan-drivers=amd -Dgallium-drivers= -Dplatforms=x11 -Dllvm=disabled \
	-Dopengl=false -Dglx=disabled -Degl=disabled -Dgbm=disabled -Dgles1=disabled -Dgles2=disabled \
	-Dvideo-codecs= -Dvulkan-layers= -Dtools= -Dbuild-tests=false -Dvalgrind=disabled \
	-Dlibunwind=disabled -Dlmsensors=disabled -Dzstd=enabled
ninja -C "$work/mesa/build"
DESTDIR="$work/inst" ninja -C "$work/mesa/build" install >/dev/null

mkdir -p "$out/lib" "$out/share/vulkan/icd.d"
cp -L "$work/inst/usr/lib/libvulkan_radeon.so" "$out/lib/"
cp -L "$drm_prefix/lib/libdrm.so.2" "$drm_prefix/lib/libdrm_amdgpu.so.1" "$out/lib/"
patchelf --set-rpath '$ORIGIN' "$out/lib/libvulkan_radeon.so"
patchelf --set-rpath '$ORIGIN' "$out/lib/libdrm_amdgpu.so.1"
strip --strip-unneeded "$out/lib/"*.so*
if [[ -d "$work/inst/usr/share/drirc.d" ]]; then
	mkdir -p "$out/share/drirc.d"
	cp "$work/inst/usr/share/drirc.d/"* "$out/share/drirc.d/"
fi
# The manifest, its library beside it in lib/ (relative paths are read from
# the manifest's own folder).
python3 - "$work/inst/usr/share/vulkan/icd.d/radeon_icd.x86_64.json" "$out/share/vulkan/icd.d/radeon_icd.x86_64.json" <<'PY'
import json, sys
icd = json.load(open(sys.argv[1]))
icd["ICD"]["library_path"] = "../../../lib/libvulkan_radeon.so"
json.dump(icd, open(sys.argv[2], "w"), indent=4)
PY
{
	echo "mesa: $MESA_TAG ($(git -C "$work/mesa" rev-parse --short HEAD))"
	echo "libdrm: $DRM_TAG"
	for p in ${patches[@]+"${patches[@]}"}; do echo "patch: $(basename "$p") $(sha256sum "$p" | cut -c1-12)"; done
} >"$out/MESA.info"
cat "$out/MESA.info"
# The newest glibc symbol it needs (must be no newer than SteamOS's).
objdump -T "$out/lib/"*.so* | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -n 1
ls -la "$out/lib"
