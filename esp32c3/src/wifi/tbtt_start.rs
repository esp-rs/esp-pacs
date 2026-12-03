#[doc = "Register `TBTT_START` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TBTT_START` writer"]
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
    #[doc = "Bits 0:25"]
    #[inline(always)]
    pub fn start_time(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:25"]
    #[inline(always)]
    pub fn start_time(&mut self) -> crate::FieldWriter<'_, TBTT_START_SPEC, 26, u32> {
        <crate::FieldWriter<'_, TBTT_START_SPEC, 26, u32>>::new(self, 0)
    }
}
#[doc = "`TBTT_START` register"]
pub struct TBTT_START_SPEC;
unsafe impl crate::RegisterSpec for TBTT_START_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
