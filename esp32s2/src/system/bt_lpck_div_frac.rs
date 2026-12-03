#[doc = "Register `BT_LPCK_DIV_FRAC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BT_LPCK_DIV_FRAC` writer"]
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
    #[doc = "Bit 24 - Set this bit to select RTC slow clock as the low power clock."]
    #[inline(always)]
    pub fn lpclk_sel_rtc_slow(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Set this bit to select 8m clock as the low power clock."]
    #[inline(always)]
    pub fn lpclk_sel_8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Set this bit to select xtal clock as the low power clock."]
    #[inline(always)]
    pub fn lpclk_sel_xtal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Set this bit to select xtal32k clock as the low power clock."]
    #[inline(always)]
    pub fn lpclk_sel_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Set this bit to enable the RTC low power clock."]
    #[inline(always)]
    pub fn lpclk_rtc_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 24 - Set this bit to select RTC slow clock as the low power clock."]
    #[inline(always)]
    pub fn lpclk_sel_rtc_slow(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Set this bit to select 8m clock as the low power clock."]
    #[inline(always)]
    pub fn lpclk_sel_8m(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Set this bit to select xtal clock as the low power clock."]
    #[inline(always)]
    pub fn lpclk_sel_xtal(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Set this bit to select xtal32k clock as the low power clock."]
    #[inline(always)]
    pub fn lpclk_sel_xtal32k(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Set this bit to enable the RTC low power clock."]
    #[inline(always)]
    pub fn lpclk_rtc_en(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 28)
    }
}
#[doc = "`BT_LPCK_DIV_FRAC` register"]
pub struct BT_LPCK_DIV_FRAC_SPEC;
unsafe impl crate::RegisterSpec for BT_LPCK_DIV_FRAC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200_0000;
}
