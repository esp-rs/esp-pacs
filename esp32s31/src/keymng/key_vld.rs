#[doc = "Register `KEY_VLD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - The status bit for key_ecdsa_192. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_ecdsa_192_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The status bit for key_ecdsa_256. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_ecdsa_256_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The status bit for key_flash. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_flash_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - The status bit for key_hmac. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_hmac_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - The status bit for key_ds. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_ds_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - The status bit for key_psram. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_psram_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - The status bit for key_ecdsa_384. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_ecdsa_384_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - The status bit for key_aes. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_aes_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - The status bit for key_mspi_lsfr. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_mspi_lsfr_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - The status bit for key_rma_nonce. 1: The key has been deployed correctly. 0: The key has not been deployed yet."]
    #[inline(always)]
    pub fn key_rma_nonce_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
#[doc = "`KEY_VLD` register"]
pub struct KEY_VLD_SPEC;
unsafe impl crate::RegisterSpec for KEY_VLD_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
