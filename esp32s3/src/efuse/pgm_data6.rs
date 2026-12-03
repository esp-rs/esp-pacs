#[doc = "Register `PGM_DATA6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PGM_DATA6` writer"]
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
    #[doc = "Bits 0:31 - The content of the 6th 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_6(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - The content of the 6th 32-bit data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_6(&mut self) -> crate::FieldWriter<'_, PGM_DATA6_SPEC, 32, u32> {
        <crate::FieldWriter<'_, PGM_DATA6_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`PGM_DATA6` register"]
pub struct PGM_DATA6_SPEC;
unsafe impl crate::RegisterSpec for PGM_DATA6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
