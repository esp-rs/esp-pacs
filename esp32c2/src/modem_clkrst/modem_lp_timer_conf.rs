#[doc = "Register `MODEM_LP_TIMER_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODEM_LP_TIMER_CONF` writer"]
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
    #[doc = "Bit 0 - ."]
    #[inline(always)]
    pub fn lp_timer_sel_rtc_slow(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - ."]
    #[inline(always)]
    pub fn lp_timer_sel_8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - ."]
    #[inline(always)]
    pub fn lp_timer_sel_xtal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - ."]
    #[inline(always)]
    pub fn lp_timer_sel_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:11 - ."]
    #[inline(always)]
    pub fn lp_timer_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - ."]
    #[inline(always)]
    pub fn lp_timer_sel_rtc_slow(&mut self) -> crate::BitWriter<'_, MODEM_LP_TIMER_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_LP_TIMER_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - ."]
    #[inline(always)]
    pub fn lp_timer_sel_8m(&mut self) -> crate::BitWriter<'_, MODEM_LP_TIMER_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_LP_TIMER_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - ."]
    #[inline(always)]
    pub fn lp_timer_sel_xtal(&mut self) -> crate::BitWriter<'_, MODEM_LP_TIMER_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_LP_TIMER_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - ."]
    #[inline(always)]
    pub fn lp_timer_sel_xtal32k(&mut self) -> crate::BitWriter<'_, MODEM_LP_TIMER_CONF_SPEC> {
        <crate::BitWriter<'_, MODEM_LP_TIMER_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:11 - ."]
    #[inline(always)]
    pub fn lp_timer_clk_div_num(&mut self) -> crate::FieldWriter<'_, MODEM_LP_TIMER_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, MODEM_LP_TIMER_CONF_SPEC, 8>>::new(self, 4)
    }
}
#[doc = "`MODEM_LP_TIMER_CONF` register"]
pub struct MODEM_LP_TIMER_CONF_SPEC;
unsafe impl crate::RegisterSpec for MODEM_LP_TIMER_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
