#version 440
// The liquid layer under the bar's shapes (Goo.qml): the Spotlight component's SVG filter, a
// Gaussian blur of the shapes then an alpha cut (alpha × 18 − 9), worked out in one pass. A blur
// is linear, so the blurred shapes are the sum of each shape blurred, and a shape blurred is, near
// its edge, the normal distribution of its signed distance: no texture, no second pass. Close
// shapes melt together with the component's fat necks, and part when their blurs no longer reach
// half coverage between them. Compiled to goo.frag.qsb (test/unit.d/shaders.sh keeps it current).

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 size;
    // The field: x, y, width, height, its corner radius, and 1 when there is one.
    vec4 box;
    float boxRadius;
    float hasBox;
    // Circles: centre x, centre y, radius, and 1 when shown.
    vec4 circle0;
    vec4 circle1;
    vec4 circle2;
    vec4 circle3;
    vec4 circle4;
    vec4 circle5;
    vec4 circle6;
    vec4 circle7;
    // How far apart two outlines still melt, in pixels: 1.35 blur radii (sigma), where two blurs
    // add up to the cut's half coverage between them.
    float reach;
    vec4 ink;
};

float roundedBox(vec2 p, vec2 half_size, float radius) {
    vec2 q = abs(p) - half_size + radius;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - radius;
}

// A shape's coverage once blurred, from its signed distance: the normal distribution's
// cumulative function (logistic approximation), sharp when nothing melts.
float coverage(float d) {
    float sigma = reach / 1.35;
    if (sigma < 0.01)
        return clamp(0.5 - d, 0.0, 1.0);
    return 1.0 / (1.0 + exp(1.702 * d / sigma));
}

float fieldDistance(vec2 p) {
    return hasBox > 0.5 ? roundedBox(p - box.xy - box.zw * 0.5, box.zw * 0.5, boxRadius) : 1e6;
}

// The filter blurs the shapes' union: a circle still under the field adds nothing to it. So a
// circle counts only as its centre comes out to the field's edge.
float circleCoverage(vec2 p, vec4 circle) {
    if (circle.w < 0.5)
        return 0.0;
    float out_of_field = hasBox > 0.5 ? clamp((fieldDistance(circle.xy) + circle.z) / circle.z, 0.0, 1.0) : 1.0;
    return coverage(length(p - circle.xy) - circle.z) * out_of_field;
}

void main() {
    vec2 p = qt_TexCoord0 * size;
    float a = hasBox > 0.5 ? coverage(fieldDistance(p)) : 0.0;
    a += circleCoverage(p, circle0);
    a += circleCoverage(p, circle1);
    a += circleCoverage(p, circle2);
    a += circleCoverage(p, circle3);
    a += circleCoverage(p, circle4);
    a += circleCoverage(p, circle5);
    a += circleCoverage(p, circle6);
    a += circleCoverage(p, circle7);
    fragColor = ink * clamp(a * 18.0 - 9.0, 0.0, 1.0) * qt_Opacity;
}
