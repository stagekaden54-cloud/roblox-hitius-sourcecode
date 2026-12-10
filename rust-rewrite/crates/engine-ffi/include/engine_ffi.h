#ifndef ENGINE_FFI_H
#define ENGINE_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define ENGINE_ABI_VERSION 1u

typedef struct EngineHandle EngineHandle;

typedef struct EngineConfigV1 {
    uint32_t struct_size;
    uint16_t tick_rate_hz;
    uint16_t reserved;
    uint32_t max_entities;
} EngineConfigV1;

typedef enum EngineStatus {
    ENGINE_STATUS_OK = 0,
    ENGINE_STATUS_INVALID_ARGUMENT = 1,
    ENGINE_STATUS_UNSUPPORTED_ABI_VERSION = 2,
    ENGINE_STATUS_INVALID_CONFIG = 3,
    ENGINE_STATUS_CAPACITY_REACHED = 4,
    ENGINE_STATUS_ENTITY_NOT_FOUND = 5,
    ENGINE_STATUS_INTERNAL_PANIC = 255
} EngineStatus;

uint32_t engine_abi_version(void);
EngineStatus engine_create(const EngineConfigV1* config, EngineHandle** out_handle);
void engine_destroy(EngineHandle* handle);
EngineStatus engine_entity_spawn(EngineHandle* handle, uint64_t* out_entity_id);
EngineStatus engine_entity_despawn(EngineHandle* handle, uint64_t entity_id);
EngineStatus engine_entity_count(const EngineHandle* handle, uint64_t* out_count);

#ifdef __cplusplus
}
#endif

#endif /* ENGINE_FFI_H */
