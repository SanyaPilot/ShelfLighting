#include <string.h>
#include <stdint.h>
#include <sys/param.h>
#include "esp_log.h"
#include "esp_timer.h"
#include "freertos/idf_additions.h"
#include "freertos/projdefs.h"
#include "led_strip.h"
#include "led_strip_types.h"
#include "sdkconfig.h"
#include "graphics.h"
#include "math.h"
#include "dither.h"

#define TARGET_FPS  60
#define SWITCH_BLANK_DELAY  1000
#define SWITCH_FADE_TIME    2000

#define TWINKLE_MIN_COUNT   4
#define TWINKLE_MAX_COUNT   24
#define TWINKLE_WIDTH       5
#define TWINKLE_MIN_GAP     2
#define TWINKLE_MAX_REROLLS 20
#define TWINKLE_DELAY       1000
#define TWINKLE_FADE_TIME   2000

#define CHASE_TARGET_FPS    30
#define CHASE_SPAWN_DELTA   20

#define RAINBOW_TARGET_FPS  30
#define RAINBOW_HUE_STEP    3

#define EFFECT_SWITCH_TIME  120000 * 1000

static const uint8_t frame_delay = 1000 / TARGET_FPS;
static const uint8_t twinkle_br_step = 255 / (TWINKLE_FADE_TIME / 1000 * TARGET_FPS);

static bool br_change_allowed = true;
static uint8_t brightness = 255;
static uint8_t frame_counter = 0;
static struct crgb buffer[CONFIG_HC_LED_COUNT] = {0};

enum twinkle_state {
    TWINKLE_GEN,
    TWINKLE_FADE_IN,
    TWINKLE_FADE_OUT,
};

enum switch_state {
    SWITCH_NONE,
    SWITCH_FADE_OUT,
    SWITCH_FADE_IN
};

enum effects {
    EFFECT_TWINKLE,
    EFFECT_RAINBOW,
    EFFECT_CHASE
};

struct effect_info {
    void (*draw)(void);
    uint32_t frame_delay;
    uint8_t max_brightness;
    bool use_fade_in;
    bool use_dither;
};

static inline void set_pixel(uint8_t i, struct crgb color)
{
    buffer[i] = color;
}

static inline void set_pixel_hsv(uint8_t i, struct chsv color)
{
    buffer[i] = hsv2rgb_rainbow(color);
}

static inline struct crgb *get_pixel(uint8_t i)
{
    return &buffer[i];
}

static inline void blank(void)
{
    memset(buffer, 0, sizeof(struct crgb) * CONFIG_HC_LED_COUNT);
}

static inline struct crgb crgb_scale(struct crgb color, uint8_t frac) {
    struct crgb res = {
        .r = scale8(color.r, frac),
        .g = scale8(color.g, frac),
        .b = scale8(color.b, frac)
    };
    return res;
}

static inline void fill_color(struct crgb color)
{
    for (uint8_t i = 0; i < CONFIG_HC_LED_COUNT; i++)
        set_pixel(i, color);
}

static void show(led_strip_handle_t strip, bool dither)
{
    uint8_t scale[3] = { brightness, brightness, brightness };
    struct dither_data dither_data;
    if (dither)
        dither_init(&dither_data, scale, frame_counter);
    for (uint8_t i = 0; i < CONFIG_HC_LED_COUNT; i++) {
        struct crgb px = buffer[i];
        if (dither) {
            dither_apply(&dither_data, &px);
            dither_step(&dither_data);
        }
        led_strip_set_pixel(strip, i, 
            scale8(px.r, scale[0]),
            scale8(px.g, scale[1]),
            scale8(px.b, scale[2])
        );
    }
    frame_counter++;
    led_strip_refresh(strip);
}

static void dither_delay(led_strip_handle_t strip, uint32_t delay)
{
    int64_t start = esp_timer_get_time();
    do {
        show(strip, true);
        vTaskDelay(0);
    } while (esp_timer_get_time() - start < delay * 1000);
}

static void fade_out(led_strip_handle_t strip, uint32_t time)
{
    uint32_t br_step = 255 / (time / 1000 * TARGET_FPS);
    while (brightness > 0) {
        brightness = qsub8(brightness, br_step);
        dither_delay(strip, frame_delay);
    }
}

static void fade_in(led_strip_handle_t strip, uint32_t time)
{
    uint32_t br_step = 255 / (time / 1000 * TARGET_FPS);
    while (brightness < 255) {
        brightness = qadd8(brightness, br_step);
        dither_delay(strip, frame_delay);
    }
}

// Twinkle effect
static struct twinkle_data {
    uint8_t state;
    uint8_t positions[TWINKLE_MAX_COUNT];
} twinkle_data = { TWINKLE_GEN, {0} };

static void twinkle_effect(void)
{
    switch (twinkle_data.state) {
        case TWINKLE_GEN:
            vTaskDelay(pdMS_TO_TICKS(TWINKLE_DELAY - frame_delay));
            blank();
            uint8_t count = randint(TWINKLE_MIN_COUNT, TWINKLE_MAX_COUNT);
            ESP_LOGI("led_task", "count: %d", count);
            for (uint8_t i = 0; i < count; i++) {
                int32_t pos = -1;
                uint8_t try_count = 0;
                while (pos < 0 && try_count < TWINKLE_MAX_REROLLS) {
                    pos = randint(TWINKLE_WIDTH / 2, CONFIG_HC_LED_COUNT - TWINKLE_WIDTH / 2 - 1);
                    for (uint8_t j = 0; j < i; j++) {
                        if (abs(pos - twinkle_data.positions[j]) < TWINKLE_WIDTH + TWINKLE_MIN_GAP) {
                            // Reroll
                            pos = -1;
                            break;
                        }
                    }
                    try_count++;
                }
                if (pos < 0)
                    continue;
                twinkle_data.positions[i] = pos;

                // Draw it
                struct chsv color = { .h = randint(0, 255), .s = 255, .v = 255 };
                set_pixel_hsv(pos, color);
                for (uint8_t j = 1; j <= TWINKLE_WIDTH / 2; j++) {
                    color.v >>= 1;
                    set_pixel_hsv(pos - j, color);
                    set_pixel_hsv(pos + j, color);
                }
            }
            brightness = 0;
            twinkle_data.state = TWINKLE_FADE_IN;
            /* fallthrough */

        case TWINKLE_FADE_IN:
            if (!br_change_allowed)
                break;
            brightness = qadd8(brightness, twinkle_br_step);
            if (brightness == 255)
                twinkle_data.state = TWINKLE_FADE_OUT;
            break;
        
        case TWINKLE_FADE_OUT:
            if (!br_change_allowed)
                break;
            brightness = qsub8(brightness, twinkle_br_step);
            if (brightness == 0)
                twinkle_data.state = TWINKLE_GEN;
            break;
    }
}

// Rainbow effect
static uint8_t rainbow_hue = 0;
static inline void rainbow_effect(void)
{
    if (br_change_allowed)
        brightness = 127;
    struct chsv color = { .h = rainbow_hue, .s = 255, .v = 255 };
    for (uint8_t i = 0; i < CONFIG_HC_LED_COUNT; i++) {
        set_pixel_hsv(i, color);
        color.h += RAINBOW_HUE_STEP;
    }
    rainbow_hue += RAINBOW_HUE_STEP;
}


// Chase effect
static uint8_t chase_spawn_delay = 0;
static inline void chase_effect(void)
{
    // Use frame counter xd
    if (frame_counter >= chase_spawn_delay) {
        // Spawn new
        struct chsv color = { .h = randint(0, 255), .s = 255, .v = 255 };
        set_pixel_hsv(CONFIG_HC_LED_COUNT - 1, color);
        frame_counter = 0;
        chase_spawn_delay = randint(CHASE_TARGET_FPS - CHASE_SPAWN_DELTA, CHASE_TARGET_FPS + CHASE_SPAWN_DELTA);
    }
    // Move parts and fade trails
    for (uint8_t i = 0; i < CONFIG_HC_LED_COUNT - 1; i++) {
        struct crgb *px = get_pixel(i);
        struct crgb *px_next = get_pixel(i+1);
        if (px->r == 0 && px->g == 0 && px->b == 0) {
            *px = *px_next;
        } else {
            *px = crgb_scale(*px, 127);
        }
    }
    struct crgb *px = get_pixel(CONFIG_HC_LED_COUNT - 1);
    *px = crgb_scale(*px, 127);
}

// Effect definition
static const struct effect_info effects[] = {
    { .draw = twinkle_effect, .frame_delay = frame_delay, .max_brightness = 255, .use_fade_in = false, .use_dither = true },
    { .draw = rainbow_effect, .frame_delay = 1000 / RAINBOW_TARGET_FPS, .max_brightness = 127, .use_fade_in = true, .use_dither = false },
    { .draw = chase_effect, .frame_delay = 1000 / CHASE_TARGET_FPS, .max_brightness = 255, .use_fade_in = false, .use_dither = false }
};

static inline void clean_effects_before_switch(void)
{
    frame_counter = 0;
    memset(&twinkle_data, 0, sizeof(twinkle_data));
    chase_spawn_delay = 0;
}

void led_task(void *param)
{
    led_strip_handle_t led_strip = (led_strip_handle_t) param;

    uint8_t effect = EFFECT_CHASE;
    int64_t switch_time = esp_timer_get_time();
    uint8_t switch_state = SWITCH_NONE;
    uint8_t br_step;

    while (1) {
        const struct effect_info *info = &effects[effect];
        info->draw();
        if (info->use_dither) {
            dither_delay(led_strip, info->frame_delay);
        } else {
            show(led_strip, false);
            vTaskDelay(pdMS_TO_TICKS(info->frame_delay));
        }

        int64_t cur_time = esp_timer_get_time();
        if (cur_time - switch_time > EFFECT_SWITCH_TIME && switch_state == SWITCH_NONE) {
            ESP_LOGI("led_task", "Switching effect!");
            switch_state = SWITCH_FADE_OUT;
            br_change_allowed = false;
            br_step = info->max_brightness / (SWITCH_FADE_TIME / info->frame_delay);
        }

        switch (switch_state) {
            case SWITCH_FADE_OUT:
                brightness = qsub8(brightness, br_step);
                if (brightness == 0) {
                    effect++;
                    if (effect > EFFECT_CHASE)
                        effect = EFFECT_TWINKLE;
                    info = &effects[effect];
                    br_step = info->max_brightness / (SWITCH_FADE_TIME / info->frame_delay);

                    // Redraw the blank framebuffer to make shure that nothing left
                    show(led_strip, false);
                    blank();
                    clean_effects_before_switch();
                    vTaskDelay(pdMS_TO_TICKS(SWITCH_BLANK_DELAY));

                    if (info->use_fade_in) {
                        switch_state = SWITCH_FADE_IN;
                    } else {
                        goto exit_switch;
                    }
                }
                break;

            case SWITCH_FADE_IN:
                brightness = qadd8(brightness, br_step);
                if (brightness >= info->max_brightness) {
                exit_switch:
                    brightness = info->max_brightness;
                    switch_state = SWITCH_NONE;
                    switch_time = cur_time;
                    br_change_allowed = true;
                }
                break;
        }
    }
}