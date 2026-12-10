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

typedef int32_t EngineStatus;
#define ENGINE_STATUS_OK ((EngineStatus)0)
#define ENGINE_STATUS_INVALID_ARGUMENT ((EngineStatus)1)
#define ENGINE_STATUS_UNSUPPORTED_ABI_VERSION ((EngineStatus)2)
#define ENGINE_STATUS_INVALID_CONFIG ((EngineStatus)3)
#define ENGINE_STATUS_CAPACITY_REACHED ((EngineStatus)4)
#define ENGINE_STATUS_ENTITY_NOT_FOUND ((EngineStatus)5)
#define ENGINE_STATUS_INTERNAL_PANIC ((EngineStatus)255)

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
