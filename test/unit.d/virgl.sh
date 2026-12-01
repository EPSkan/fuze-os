#!/bin/bash
# Exercise the renderer used by QEMU against the Mac's actual OpenGL driver.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"

[[ $(uname -s) == Darwin ]] || { skip "virgl: not a Mac"; exit 0; }
runtime=$ROOT/build/runtime
prefix=$runtime/prefix
[[ -f $prefix/lib/libvirglrenderer.dylib ]] || { skip "virgl: run mac/runtime first"; exit 0; }
source_dir=$(echo "$runtime"/virglrenderer-*)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cat >"$tmp/probe.c" <<'C'
#include <OpenGL/OpenGL.h>
#include <OpenGL/gl3.h>
#include <stdio.h>
#include "virglrenderer.h"
#include "virgl_hw.h"

static CGLPixelFormatObj format;
static void *create(void *cookie, int output, struct virgl_renderer_gl_ctx_param *params)
{
    CGLContextObj context = NULL;
    CGLCreateContext(format, NULL, &context);
    return context;
}
static void destroy(void *cookie, void *context) { CGLDestroyContext(context); }
static int current(void *cookie, int output, void *context) { return CGLSetCurrentContext(context); }
static void fence(void *cookie, uint32_t id) {}

int main(void)
{
    CGLPixelFormatAttribute attributes[] = {
        kCGLPFAOpenGLProfile, (CGLPixelFormatAttribute)kCGLOGLPVersion_GL4_Core,
        kCGLPFAAccelerated, 0
    };
    GLint count;
    if (CGLChoosePixelFormat(attributes, &format, &count) != kCGLNoError) return 1;
    struct virgl_renderer_callbacks callbacks = {
        .version = 1, .write_fence = fence, .create_gl_context = create,
        .destroy_gl_context = destroy, .make_current = current
    };
    if (virgl_renderer_init(&callbacks, 0, &callbacks)) return 1;
    struct virgl_caps_v2 caps = {0};
    virgl_renderer_fill_caps(2, 2, &caps);
    unsigned rgba = VIRGL_FORMAT_R8G8B8A8_UNORM;
    printf("%s: max_samples=%u, RGBA8 multisample=%u\n", glGetString(GL_RENDERER),
           caps.v1.max_samples, (caps.supported_multisample_formats.bitmask[rgba / 32] >> (rgba % 32)) & 1);
    if (caps.v1.max_samples < 4 ||
        !(caps.supported_multisample_formats.bitmask[rgba / 32] & (1u << (rgba % 32)))) return 1;
    for (unsigned samples = 1; samples <= 4; samples *= 2) {
        struct virgl_renderer_resource_create_args resource = {
            .handle = samples, .target = 2, .format = rgba, .bind = VIRGL_BIND_RENDER_TARGET,
            .width = 32, .height = 32, .depth = 1, .array_size = 1, .nr_samples = samples
        };
        while (glGetError() != GL_NO_ERROR) {}
        if (virgl_renderer_resource_create(&resource, NULL, 0) || glGetError() != GL_NO_ERROR) return 1;
        struct virgl_renderer_resource_info info = {0};
        if (virgl_renderer_resource_get_info(samples, &info)) return 1;
        GLenum target = samples > 1 ? GL_TEXTURE_2D_MULTISAMPLE : GL_TEXTURE_2D;
        glBindTexture(target, info.tex_id);
        GLint actual = 0;
        glGetTexLevelParameteriv(target, 0, GL_TEXTURE_WIDTH, &actual);
        if (actual != 32) return 1;
        if (samples > 1) {
            glGetTexLevelParameteriv(target, 0, GL_TEXTURE_SAMPLES, &actual);
            if (actual < samples) return 1;
        }
        glBindTexture(target, 0);
        if (glGetError() != GL_NO_ERROR) return 1;
        virgl_renderer_resource_unref(samples);
    }
    virgl_renderer_cleanup(&callbacks);
    CGLDestroyPixelFormat(format);
    return 0;
}
C
cc -Wno-deprecated-declarations -I"$prefix/include/virgl" -I"$source_dir/src" \
  "$tmp/probe.c" -L"$prefix/lib" -lvirglrenderer -framework OpenGL -o "$tmp/probe"
"$tmp/probe" || fail "virgl: RGBA8 supports real 2x and 4x multisample textures"
pass "virgl: RGBA8 supports real 2x and 4x multisample textures"
