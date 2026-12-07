#[doc = "Register `MODEM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODEM_CONF` writer"]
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
    #[doc = "Bit 0 - This field indicates if modem_apb clock is enable. 0: disable, 1: enable(default)."]
    #[inline(always)]
    pub fn modem_apb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this file as 1 to reset modem-subsystem."]
    #[inline(always)]
    pub fn modem_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This field indicates if modem source clock is enable. 0: disable, 1: enable(default)."]
    #[inline(always)]
    pub fn modem_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - modem clk source sel"]
    #[inline(always)]
    pub fn modem_clk_source_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - modem clk source pll on"]
    #[inline(always)]
    pub fn modem_pll_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - modem clk source xtal on"]
    #[inline(always)]
    pub fn modem_xtal_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This field indicates if modem_apb clock is enable. 0: disable, 1: enable(default)."]
    #[inline(always)]
    pub fn modem_apb_clk_en(&mut self) -> crate::BitWriter<'_, MODEM_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this file as 1 to reset modem-subsystem."]
    #[inline(always)]
    pub fn modem_rst_en(&mut self) -> crate::BitWriter<'_, MODEM_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - This field indicates if modem source clock is enable. 0: disable, 1: enable(default)."]
    #[inline(always)]
    pub fn modem_clk_en(&mut self) -> crate::BitWriter<'_, MODEM_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - modem clk source sel"]
    #[inline(always)]
    pub fn modem_clk_source_sel(&mut self) -> crate::BitWriter<'_, MODEM_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - modem clk source pll on"]
    #[inline(always)]
    pub fn modem_pll_clk_en(&mut self) -> crate::BitWriter<'_, MODEM_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - modem clk source xtal on"]
    #[inline(always)]
    pub fn modem_xtal_clk_en(&mut self) -> crate::BitWriter<'_, MODEM_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_CONF_SPEC>>::new(self, 5)
    }
}
#[doc = "`MODEM_CONF` register"]
pub struct MODEM_CONF_SPEC;
unsafe impl crate::RegisterSpec for MODEM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x25;
}
