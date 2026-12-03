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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to make channel0 clock free run."]
    #[inline(always)]
    pub fn chnl0_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to make channel1 clock free run."]
    #[inline(always)]
    pub fn chnl1_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to make channel0 outfifo clock free run."]
    #[inline(always)]
    pub fn chnl0_outfifo_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to make channel0 infifo clock free run."]
    #[inline(always)]
    pub fn chnl0_infifo_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to make channel1 outfifo clock free run."]
    #[inline(always)]
    pub fn chnl1_outfifo_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to make channel1 infifo clock free run."]
    #[inline(always)]
    pub fn chnl1_infifo_clk_fo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to make channel0 clock free run."]
    #[inline(always)]
    pub fn chnl0_clk_fo(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to make channel1 clock free run."]
    #[inline(always)]
    pub fn chnl1_clk_fo(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to make channel0 outfifo clock free run."]
    #[inline(always)]
    pub fn chnl0_outfifo_clk_fo(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to make channel0 infifo clock free run."]
    #[inline(always)]
    pub fn chnl0_infifo_clk_fo(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to make channel1 outfifo clock free run."]
    #[inline(always)]
    pub fn chnl1_outfifo_clk_fo(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to make channel1 infifo clock free run."]
    #[inline(always)]
    pub fn chnl1_infifo_clk_fo(&mut self) -> crate::BitWriter<'_, SYS_SPEC> {
        <crate::BitWriter<'_, SYS_SPEC>>::new(self, 6)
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
