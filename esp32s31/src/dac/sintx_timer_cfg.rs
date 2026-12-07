#[doc = "Register `SINTX_TIMER_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SINTX_TIMER_CFG` writer"]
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
    #[doc = "Bit 0 - 1:enables using dac timer to reduce output frequency 0:no data output"]
    #[inline(always)]
    pub fn sintx_timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:24 - dac sintx timer wait target"]
    #[inline(always)]
    pub fn sintx_timer_target(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new((self.bits >> 1) & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1:enables using dac timer to reduce output frequency 0:no data output"]
    #[inline(always)]
    pub fn sintx_timer_en(&mut self) -> crate::BitWriter<'_, SINTX_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, SINTX_TIMER_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:24 - dac sintx timer wait target"]
    #[inline(always)]
    pub fn sintx_timer_target(&mut self) -> crate::FieldWriter<'_, SINTX_TIMER_CFG_SPEC, 24, u32> {
        <crate::FieldWriter<'_, SINTX_TIMER_CFG_SPEC, 24, u32>>::new(self, 1)
    }
}
#[doc = "`SINTX_TIMER_CFG` register"]
pub struct SINTX_TIMER_CFG_SPEC;
unsafe impl crate::RegisterSpec for SINTX_TIMER_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
