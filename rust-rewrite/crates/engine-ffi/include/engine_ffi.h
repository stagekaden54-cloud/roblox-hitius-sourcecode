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

typedef struct EngineTransformV1 {
    float position[3];
    float rotation_xyzw[4];
    float scale[3];
} EngineTransformV1;

typedef struct EngineEntityTransformV1 {
    uint64_t entity_id;
    EngineTransformV1 transform;
} EngineEntityTransformV1;

uint32_t engine_abi_version(void);
EngineStatus engine_create(const EngineConfigV1* config, EngineHandle** out_handle);
void engine_destroy(EngineHandle* handle);
EngineStatus engine_entity_spawn(EngineHandle* handle, uint64_t* out_entity_id);
EngineStatus engine_entity_despawn(EngineHandle* handle, uint64_t entity_id);
EngineStatus engine_entity_set_transform(
    EngineHandle* handle,
    uint64_t entity_id,
    const EngineTransformV1* transform
);
EngineStatus engine_world_copy_transforms(
    const EngineHandle* handle,
    uint64_t after_entity_id,
    EngineEntityTransformV1* out_entities,
    uint32_t capacity,
    uint32_t* out_written,
    uint32_t* out_remaining
);
EngineStatus engine_entity_count(const EngineHandle* handle, uint64_t* out_count);

#ifdef __cplusplus
}
#endif

#endif /* ENGINE_FFI_H */
