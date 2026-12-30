#pragma once

#include <stdint.h>
#include "graphics.h"
#include "math.h"

#define VIRTUAL_BITS 1

struct dither_data {
    uint8_t d[3];
    uint8_t e[3];
};

static inline uint8_t dither_phase(uint8_t frame)
{
    frame &= (0x01 << VIRTUAL_BITS) - 1;
    uint8_t q = 0;
    if (frame & 0x01) { q |= 0x80; }
    if (frame & 0x02) { q |= 0x40; }
    if (frame & 0x04) { q |= 0x20; }
    if (frame & 0x08) { q |= 0x10; }
    if (frame & 0x10) { q |= 0x08; }
    if (frame & 0x20) { q |= 0x04; }
    if (frame & 0x40) { q |= 0x02; }
    if (frame & 0x80) { q |= 0x01; }
    q += 0x01 << (7 - VIRTUAL_BITS);
    return q;
}

static inline void dither_init(struct dither_data *data, uint8_t scale[3], uint8_t frame)
{
    const uint8_t q = dither_phase(frame);
    for (int i = 0; i < 3; i++) {
        const uint8_t s = scale[i];
        uint8_t range = s ? (256 / s) + 1 : 0;
        uint8_t d = scale8(q, range);
        if (d) { --d; }
        data->d[i] = d;
        if (range) { --range; }
        data->e[i] = range;
    }
}

static inline void dither_step(struct dither_data *data)
{
    data->d[0] = data->e[0] - data->d[0];
    data->d[1] = data->e[1] - data->d[1];
    data->d[2] = data->e[2] - data->d[2];
}

static inline void dither_apply(struct dither_data *data, struct crgb *pixel)
{
    for (uint8_t i = 0; i < 3; i++) {
        uint8_t b = pixel->raw[i];
        pixel->raw[i] = b ? qadd8(b, data->d[i]) : 0;
    }
}
