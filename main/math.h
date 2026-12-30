#pragma once

#include <stdint.h>
#include "esp_random.h"

static inline uint32_t randint(uint32_t min, uint32_t max)
{
    return esp_random() % (max - min + 1) + min;
}

// Functions from FastLED
static inline uint8_t scale8(uint8_t val, uint8_t scale)
{
    return ((uint16_t)val * ((uint16_t)scale + 1)) >> 8;
}

static inline uint8_t scale8_video(uint8_t val, uint8_t scale)
{
    return (((uint16_t)val * scale) >> 8)
           + ((val && scale) ? 1 : 0);
}

static inline uint8_t qadd8(uint8_t a, uint8_t b)
{
    uint32_t res = a + b;
    if (res > 255)
        res = 255;
    return res;
}

static inline uint8_t qsub8(uint8_t a, uint8_t b)
{
    int32_t res = a - b;
    if (res < 0)
        res = 0;
    return res;
}
