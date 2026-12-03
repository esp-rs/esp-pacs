#[doc = "Register `SYS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYS` writer"]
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
    #[doc = "Bit 0 - write this bit to set the bitscrambler tx loop back to DMA rx"]
    #[inline(always)]
    pub fn loop_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 31 - Write this bit to enable the configuration register clock to be always-on. 0: turn on during access, 1: always-on."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - write this bit to set the bitscrambler tx loop back to DMA rx"]
    #[inline(always)]
    pub fn loop_mode(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 31 - Write this bit to enable the configuration register clock to be always-on. 0: turn on during access, 1: always-on."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 31)
    }
}
#[doc = "`SYS` register"]
pub struct SYS_SPEC;
unsafe impl crate::RegisterSpec for SYS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
