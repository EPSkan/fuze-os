#!/bin/bash
# The delivered mesh preserves texture orientation on every supported edge and absorbs its last row.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
if ! pkg-config --exists hyprutils 2>/dev/null; then
  in_build_machine "${BASH_SOURCE[0]}"
fi
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
awk '
  /^diff --git/ { header = ($0 ~ /DockMesh.hpp/); next }
  header && /^\+[^+]/ { print substr($0, 2) }
' "$ROOT/packaging/hyprland/dock-animation.patch" > "$scratch/DockMesh.hpp"
cat > "$scratch/OpenGL.hpp" <<'CPP'
#pragma once
#include <hyprutils/math/Box.hpp>
#include <vector>
using Hyprutils::Math::Vector2D;
using Hyprutils::Math::CBox;
template<typename T, typename U> T sc(U value) { return static_cast<T>(value); }
struct SDockAnimationData { CBox source, target; float progress; int edge; bool genie; };
namespace Render::GL { struct SVertex { float x, y, u, v; }; }
CPP
cat > "$scratch/test.cpp" <<'CPP'
#include "DockMesh.hpp"
#include <cassert>
int main() {
    const Vector2D screen{800, 600};
    const CBox targets[] = {{350, 550, 48, 48}, {0, 300, 48, 48}, {750, 300, 48, 48}};
    for (int edge = 0; edge < 3; ++edge) {
        for (bool genie : {false, true}) {
            SDockAnimationData data{{100, 80, 200, 160}, targets[edge], 0, edge, genie};
            for (float progress : {0.F, 0.25F, 0.5F, 0.75F, 1.F}) {
                data.progress = progress;
                const auto vertices = Render::GL::dockVertices(data, screen);
                assert(!vertices.empty() && vertices.size() % 6 == 0);
                for (const auto& v : vertices) {
                    assert(std::isfinite(v.x) && std::isfinite(v.y));
                    assert(v.u >= 0 && v.u <= 1 && v.v >= 0 && v.v <= 1);
                    if (progress == 0) {
                        assert(std::abs(v.x - v.u) < 0.00001 && std::abs(v.y - v.v) < 0.00001);
                    }
                    if (progress == 1 && genie) {
                        const double mouth = edge == 0 ? (targets[edge].y + 24) / screen.y : (targets[edge].x + 24) / screen.x;
                        assert(std::abs((edge == 0 ? v.y : v.x) - mouth) < 0.00001);
                    }
                    if (progress == 1 && !genie) {
                        assert(v.x * screen.x >= targets[edge].x - 0.001 && v.x * screen.x <= targets[edge].x + 48.001);
                        assert(v.y * screen.y >= targets[edge].y - 0.001 && v.y * screen.y <= targets[edge].y + 48.001);
                    }
                }
            }
        }
    }
}
CPP
read -r -a flags <<< "$(pkg-config --cflags --libs hyprutils)"
c++ -std=c++23 "$scratch/test.cpp" "${flags[@]}" -o "$scratch/test"
"$scratch/test"
pass "dock animation: orientation, absorption, finite geometry and scale on all three edges"
