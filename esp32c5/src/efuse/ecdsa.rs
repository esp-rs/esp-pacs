#[doc = "Register `ECDSA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ECDSA` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - Configures which block to use for ECDSA P192 key output."]
    #[inline(always)]
    pub fn cfg_ecdsa_p192_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Configures which block to use for ECDSA P256 key output."]
    #[inline(always)]
    pub fn cfg_ecdsa_p256_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - Configures which block to use for ECDSA P384 key low part output."]
    #[inline(always)]
    pub fn cfg_ecdsa_p384_l_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Configures which block to use for ECDSA P384 key high part output."]
    #[inline(always)]
    pub fn cfg_ecdsa_p384_h_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - Represents which block is used for ECDSA P192 key output."]
    #[inline(always)]
    pub fn cur_ecdsa_p192_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 20:23 - Represents which block is used for ECDSA P256 key output."]
    #[inline(always)]
    pub fn cur_ecdsa_p256_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - Represents which block is used for ECDSA P384 key low part output."]
    #[inline(always)]
    pub fn cur_ecdsa_p384_l_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bits 28:31 - Represents which block is used for ECDSA P384 key high part output."]
    #[inline(always)]
    pub fn cur_ecdsa_p384_h_blk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures which block to use for ECDSA P192 key output."]
    #[inline(always)]
    pub fn cfg_ecdsa_p192_blk(&mut self) -> crate::FieldWriter<'_, ECDSA_SPEC, 4> {
        <crate::FieldWriter<'_, ECDSA_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - Configures which block to use for ECDSA P256 key output."]
    #[inline(always)]
    pub fn cfg_ecdsa_p256_blk(&mut self) -> crate::FieldWriter<'_, ECDSA_SPEC, 4> {
        <crate::FieldWriter<'_, ECDSA_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - Configures which block to use for ECDSA P384 key low part output."]
    #[inline(always)]
    pub fn cfg_ecdsa_p384_l_blk(&mut self) -> crate::FieldWriter<'_, ECDSA_SPEC, 4> {
        <crate::FieldWriter<'_, ECDSA_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - Configures which block to use for ECDSA P384 key high part output."]
    #[inline(always)]
    pub fn cfg_ecdsa_p384_h_blk(&mut self) -> crate::FieldWriter<'_, ECDSA_SPEC, 4> {
        <crate::FieldWriter<'_, ECDSA_SPEC, 4>>::new(self, 12)
    }
}
#[doc = "`ECDSA` register"]
pub struct ECDSA_SPEC;
unsafe impl crate::RegisterSpec for ECDSA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
