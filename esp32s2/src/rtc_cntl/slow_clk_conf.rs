#[doc = "Register `SLOW_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLOW_CLK_CONF` writer"]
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
    #[doc = "Bit 22 - Synchronizes the reg_rtc_ana_clk_div bus. Note that you have to invalidate the bus before switching clock, and validate the new clock."]
    #[inline(always)]
    pub fn ana_clk_div_vld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:30 - Set the rtc_clk divider."]
    #[inline(always)]
    pub fn ana_clk_div(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0xff) as u8)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn slow_clk_next_edge(&self) -> crate::BitReader {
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
    #[doc = "Bit 22 - Synchronizes the reg_rtc_ana_clk_div bus. Note that you have to invalidate the bus before switching clock, and validate the new clock."]
    #[inline(always)]
    pub fn ana_clk_div_vld(&mut self) -> crate::BitWriter<'_, SLOW_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, SLOW_CLK_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:30 - Set the rtc_clk divider."]
    #[inline(always)]
    pub fn ana_clk_div(&mut self) -> crate::FieldWriter<'_, SLOW_CLK_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, SLOW_CLK_CONF_SPEC, 8>>::new(self, 23)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn slow_clk_next_edge(&mut self) -> crate::BitWriter<'_, SLOW_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, SLOW_CLK_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`SLOW_CLK_CONF` register"]
pub struct SLOW_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for SLOW_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0040_0000;
}
