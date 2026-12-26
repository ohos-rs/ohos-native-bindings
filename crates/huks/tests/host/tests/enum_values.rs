#![allow(non_upper_case_globals)]

use ohos_huks_binding::sys::*;
use ohos_huks_binding::{
    HuksCipherMode, HuksKeyAlg, HuksKeyDigest, HuksKeyPadding, HuksKeyPurpose, HuksValue,
    IntoHuksValue,
};

#[test]
fn enum_params_use_native_constants() {
    assert_eq!(
        HuksKeyAlg::Rsa.into_huks_value(),
        HuksValue::Uint(OH_Huks_KeyAlg_OH_HUKS_ALG_RSA as u32)
    );
    assert_eq!(
        HuksKeyAlg::Aes.into_huks_value(),
        HuksValue::Uint(OH_Huks_KeyAlg_OH_HUKS_ALG_AES as u32)
    );
    assert_eq!(
        HuksKeyPurpose::Sign.into_huks_value(),
        HuksValue::Uint(OH_Huks_KeyPurpose_OH_HUKS_KEY_PURPOSE_SIGN as u32)
    );
    assert_eq!(
        HuksKeyPurpose::Verify.into_huks_value(),
        HuksValue::Uint(OH_Huks_KeyPurpose_OH_HUKS_KEY_PURPOSE_VERIFY as u32)
    );
    assert_eq!(
        HuksKeyDigest::Sha256.into_huks_value(),
        HuksValue::Uint(OH_Huks_KeyDigest_OH_HUKS_DIGEST_SHA256 as u32)
    );
    assert_eq!(
        HuksKeyPadding::Pss.into_huks_value(),
        HuksValue::Uint(OH_Huks_KeyPadding_OH_HUKS_PADDING_PSS as u32)
    );
    assert_eq!(
        HuksCipherMode::Gcm.into_huks_value(),
        HuksValue::Uint(OH_Huks_CipherMode_OH_HUKS_MODE_GCM as u32)
    );
}
