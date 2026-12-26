/*
 * The HUKS binding links the complete native HUKS library. These host-only
 * symbols satisfy that link name; the enum conversion tests call none of them.
 */
#define HUKS_STUB(name) void name(void) {}

HUKS_STUB(OH_Huks_GetSdkVersion)
HUKS_STUB(OH_Huks_GenerateKeyItem)
HUKS_STUB(OH_Huks_ImportKeyItem)
HUKS_STUB(OH_Huks_ImportWrappedKeyItem)
HUKS_STUB(OH_Huks_ExportPublicKeyItem)
HUKS_STUB(OH_Huks_DeleteKeyItem)
HUKS_STUB(OH_Huks_GetKeyItemParamSet)
HUKS_STUB(OH_Huks_IsKeyItemExist)
HUKS_STUB(OH_Huks_AttestKeyItem)
HUKS_STUB(OH_Huks_AnonAttestKeyItem)
HUKS_STUB(OH_Huks_InitSession)
HUKS_STUB(OH_Huks_UpdateSession)
HUKS_STUB(OH_Huks_FinishSession)
HUKS_STUB(OH_Huks_AbortSession)
HUKS_STUB(OH_Huks_ListAliases)
HUKS_STUB(OH_Huks_WrapKey)
HUKS_STUB(OH_Huks_UnwrapKey)
HUKS_STUB(OH_Huks_InitParamSet)
HUKS_STUB(OH_Huks_AddParams)
HUKS_STUB(OH_Huks_BuildParamSet)
HUKS_STUB(OH_Huks_FreeParamSet)
HUKS_STUB(OH_Huks_CopyParamSet)
HUKS_STUB(OH_Huks_GetParam)
HUKS_STUB(OH_Huks_FreshParamSet)
HUKS_STUB(OH_Huks_IsParamSetTagValid)
HUKS_STUB(OH_Huks_IsParamSetValid)
HUKS_STUB(OH_Huks_CheckParamMatch)
HUKS_STUB(OH_Huks_FreeKeyAliasSet)
