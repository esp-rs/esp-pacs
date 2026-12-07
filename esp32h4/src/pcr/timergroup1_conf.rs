#[doc = "Register `TIMERGROUP1_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMERGROUP1_CONF` writer"]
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
    #[doc = "Bit 0 - Set 1 to enable timer_group1 apb clock"]
    #[inline(always)]
    pub fn tg1_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to reset timer_group1 module"]
    #[inline(always)]
    pub fn tg1_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Query this field after reset timer_group1 wdt module"]
    #[inline(always)]
    pub fn tg1_wdt_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Query this field after reset timer_group1 timer0 module"]
    #[inline(always)]
    pub fn tg1_timer0_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Query this field after reset timer_group1 timer1 module"]
    #[inline(always)]
    pub fn tg1_timer1_ready(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to enable timer_group1 apb clock"]
    #[inline(always)]
    pub fn tg1_clk_en(&mut self) -> crate::BitWriter<'_, TIMERGROUP1_CONF_SPEC> {
        <crate::BitWriter<'_, TIMERGROUP1_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to reset timer_group1 module"]
    #[inline(always)]
    pub fn tg1_rst_en(&mut self) -> crate::BitWriter<'_, TIMERGROUP1_CONF_SPEC> {
        <crate::BitWriter<'_, TIMERGROUP1_CONF_SPEC>>::new(self, 1)
    }
}
#[doc = "`TIMERGROUP1_CONF` register"]
pub struct TIMERGROUP1_CONF_SPEC;
unsafe impl crate::RegisterSpec for TIMERGROUP1_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1d;
}
