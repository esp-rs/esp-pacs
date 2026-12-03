#[doc = "Register `TRIGGER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TRIGGER` writer"]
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
    #[doc = "Bit 2 - Configure the memory writing mode. \\\\0: Non-loop mode. \\\\1: Loop mode\\\\"]
    #[inline(always)]
    pub fn mem_loop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configure whether or not enable automatic restart function for the encoder.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn restart_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configure whether to enable the encoder.\\\\0: Invalid \\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn on(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configure whether to disable the encoder.\\\\0: Invalid \\\\1: Disable\\\\"]
    #[inline(always)]
    pub fn off(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configure the memory writing mode. \\\\0: Non-loop mode. \\\\1: Loop mode\\\\"]
    #[inline(always)]
    pub fn mem_loop(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configure whether or not enable automatic restart function for the encoder.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn restart_ena(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 3)
    }
}
#[doc = "`TRIGGER` register"]
pub struct TRIGGER_SPEC;
unsafe impl crate::RegisterSpec for TRIGGER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0c;
}
