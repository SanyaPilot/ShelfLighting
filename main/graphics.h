#pragma once

#include <stdint.h>
#include "math.h"

struct crgb {
    union {
        struct {
            uint8_t r;
            uint8_t g;
            uint8_t b;
        };
        uint8_t raw[3];
    };
};

struct chsv {
    union {
        struct {
            uint8_t h;
            uint8_t s;
            uint8_t v;
        };
        uint8_t raw[3];
    };
};

// Fancy HSV to RGB function from the FastLED library
#define FORCE_REFERENCE(var)  asm volatile( "" : : "r" (var) )

struct crgb hsv2rgb_rainbow(const struct chsv hsv)
{
    // Yellow has a higher inherent brightness than
    // any other color; 'pure' yellow is perceived to
    // be 93% as bright as white.  In order to make
    // yellow appear the correct relative brightness,
    // it has to be rendered brighter than all other
    // colors.
    // Level Y1 is a moderate boost, the default.
    // Level Y2 is a strong boost.
    const uint8_t Y1 = 1;
    const uint8_t Y2 = 0;
 
    // G2: Whether to divide all greens by two.
    // Depends GREATLY on your particular LEDs
    const uint8_t G2 = 0;
 
    // Gscale: what to scale green down by.
    // Depends GREATLY on your particular LEDs
    const uint8_t Gscale = 0;
 
 
    uint8_t hue = hsv.h;
    uint8_t sat = hsv.s;
    uint8_t val = hsv.v;
 
    uint8_t offset = hue & 0x1F; // 0..31
 
    // offset8 = offset * 8
    uint8_t offset8 = offset;
    // On ARM and other non-AVR platforms, we just shift 3.
    offset8 <<= 3;
 
    uint8_t third = scale8( offset8, (256 / 3)); // max = 85
 
    uint8_t r, g, b;
 
    if( ! (hue & 0x80) ) {
        // 0XX
        if( ! (hue & 0x40) ) {
            // 00X
            //section 0-1
            if( ! (hue & 0x20) ) {
                // 000
                //case 0: // R -> O
                r = 255 - third;
                g = third;
                b = 0;
                FORCE_REFERENCE(b);
            } else {
                // 001
                //case 1: // O -> Y
                if( Y1 ) {
                    r = 171;
                    g = 85 + third ;
                    b = 0;
                    FORCE_REFERENCE(b);
                }
                if( Y2 ) {
                    r = 170 + third;
                    //uint8_t twothirds = (third << 1);
                    uint8_t twothirds = scale8( offset8, ((256 * 2) / 3)); // max=170
                    g = 85 + twothirds;
                    b = 0;
                    FORCE_REFERENCE(b);
                }
            }
        } else {
            //01X
            // section 2-3
            if( !  (hue & 0x20) ) {
                // 010
                //case 2: // Y -> G
                if( Y1 ) {
                    //uint8_t twothirds = (third << 1);
                    uint8_t twothirds = scale8( offset8, ((256 * 2) / 3)); // max=170
                    r = 171 - twothirds;
                    g = 170 + third;
                    b = 0;
                    FORCE_REFERENCE(b);
                }
                if( Y2 ) {
                    r = 255 - offset8;
                    g = 255;
                    b = 0;
                    FORCE_REFERENCE(b);
                }
            } else {
                // 011
                // case 3: // G -> A
                r = 0;
                FORCE_REFERENCE(r);
                g = 255 - third;
                b = third;
            }
        }
    } else {
        // section 4-7
        // 1XX
        if( ! (hue & 0x40) ) {
            // 10X
            if( ! ( hue & 0x20) ) {
                // 100
                //case 4: // A -> B
                r = 0;
                FORCE_REFERENCE(r);
                //uint8_t twothirds = (third << 1);
                uint8_t twothirds = scale8( offset8, ((256 * 2) / 3)); // max=170
                g = 171 - twothirds; //K170?
                b = 85  + twothirds;
 
            } else {
                // 101
                //case 5: // B -> P
                r = third;
                g = 0;
                FORCE_REFERENCE(g);
                b = 255 - third;
 
            }
        } else {
            if( !  (hue & 0x20)  ) {
                // 110
                //case 6: // P -- K
                r = 85 + third;
                g = 0;
                FORCE_REFERENCE(g);
                b = 171 - third;
 
            } else {
                // 111
                //case 7: // K -> R
                r = 170 + third;
                g = 0;
                FORCE_REFERENCE(g);
                b = 85 - third;
 
            }
        }
    }
 
    // This is one of the good places to scale the green down,
    // although the client can scale green down as well.
    if( G2 ) g = g >> 1;
    // Deliberately the cleaning variant. The _LEAVING_R1_DIRTY form only pays
    // off when several calls are batched before one cleanup_R1(), and this is a
    // lone call whose dirty R1 outlives it on three separate paths: sat == 255
    // and val == 255 both skip their blocks entirely, and the sat == 0 branch
    // below just assigns 255s. Any of those returns to the caller with AVR's
    // __zero_reg__ non-zero. See issue #668.
    if( Gscale ) g = scale8_video( g, Gscale);
 
    // Scale down colors if we're desaturated at all
    // and add the brightness_floor to r, g, and b.
    if( sat != 255 ) {
        if( sat == 0) {
            r = 255; b = 255; g = 255;
        } else {
            uint8_t desat = 255 - sat;
            desat = scale8_video( desat, desat);
 
            uint8_t satscale = 255 - desat;
            //satscale = sat; // uncomment to revert to pre-2021 saturation behavior
 
            //nscale8x3_video( r, g, b, sat);
            r = scale8( r, satscale);
            g = scale8( g, satscale);
            b = scale8( b, satscale);
            uint8_t brightness_floor = desat;
            r += brightness_floor;
            g += brightness_floor;
            b += brightness_floor;
        }
    }
 
    // Now scale everything down if we're at value < 255.
    if( val != 255 ) {
 
        // This call is followed by branching before any other scale8 batch,
        // so use the cleaning form rather than carrying dirty R1 through C++.
        val = scale8_video( val, val);
        if( val == 0 ) {
            r=0; g=0; b=0;
        } else {
            // nscale8x3_video( r, g, b, val);
            r = scale8( r, val);
            g = scale8( g, val);
            b = scale8( b, val);
        }
    }

    struct crgb rgb = { .r = r, .g = g, .b = b };
    return rgb;
}
