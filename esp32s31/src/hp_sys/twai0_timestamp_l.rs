#[doc = "Register `TWAI0_TIMESTAMP_L` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TWAI0_TIMESTAMP_L` writer"]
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
    #[doc = "Bits 0:31 - This field used to set lower 32bits of timestamp hp twai0"]
    #[inline(always)]
    pub fn twai0_timestamp_i(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - This field used to set lower 32bits of timestamp hp twai0"]
    #[inline(always)]
    pub fn twai0_timestamp_i(&mut self) -> crate::FieldWriter<'_, TWAI0_TIMESTAMP_L_SPEC, 32, u32> {
        <crate::FieldWriter<'_, TWAI0_TIMESTAMP_L_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`TWAI0_TIMESTAMP_L` register"]
pub struct TWAI0_TIMESTAMP_L_SPEC;
unsafe impl crate::RegisterSpec for TWAI0_TIMESTAMP_L_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
