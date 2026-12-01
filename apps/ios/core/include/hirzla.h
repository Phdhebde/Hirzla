/*
 * hirzla.h — the C interface of libhirzla_ios.a (ADR 0090, decision 2).
 *
 * One call takes a JSON command (UTF-8) and returns a JSON reply; the reply is owned by the
 * library until hirzla_buffer_free, which erases it before freeing it. The first command is
 * {"cmd":"start","dir":"<the application's private directory>"}. See apps/ios/core/src/bridge.rs
 * for the commands, and docs/adr/0090-application-ios.md.
 *
 * Calls block (Argon2id, Face ID): never call from the main thread. Calls are serialised by
 * the library.
 */
#ifndef HIRZLA_H
#define HIRZLA_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* A reply. Read ptr[0..len), then pass the value, unchanged, to hirzla_buffer_free once. */
typedef struct HirzlaBuffer {
    uint8_t *ptr;
    size_t len;
    size_t cap;
} HirzlaBuffer;

/*
 * request points to len readable bytes that stay valid and unmodified during the call. The
 * caller erases them afterwards if they hold a password.
 */
HirzlaBuffer hirzla_call(const uint8_t *request, size_t len);

/* Erases and frees a reply of hirzla_call. Each reply is freed exactly once. */
void hirzla_buffer_free(HirzlaBuffer buffer);

#ifdef __cplusplus
}
#endif

#endif /* HIRZLA_H */
