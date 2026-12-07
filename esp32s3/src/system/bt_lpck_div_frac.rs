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
    #[doc = "Bits 0:11 - This field is lower power clock frequent division factor b"]
    #[inline(always)]
    pub fn bt_lpck_div_b(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:23 - This field is lower power clock frequent division factor a"]
    #[inline(always)]
    pub fn bt_lpck_div_a(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x0fff) as u16)
    }
    #[doc = "Bit 24 - Set 1 to select rtc-slow clock as rtc low power clock"]
    #[inline(always)]
    pub fn lpclk_sel_rtc_slow(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Set 1 to select 8m clock as rtc low power clock"]
    #[inline(always)]
    pub fn lpclk_sel_8m(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Set 1 to select xtal clock as rtc low power clock"]
    #[inline(always)]
    pub fn lpclk_sel_xtal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Set 1 to select xtal32k clock as low power clock"]
    #[inline(always)]
    pub fn lpclk_sel_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Set 1 to enable RTC low power clock"]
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
    #[doc = "Bits 0:11 - This field is lower power clock frequent division factor b"]
    #[inline(always)]
    pub fn bt_lpck_div_b(&mut self) -> crate::FieldWriter<'_, BT_LPCK_DIV_FRAC_SPEC, 12, u16> {
        <crate::FieldWriter<'_, BT_LPCK_DIV_FRAC_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 12:23 - This field is lower power clock frequent division factor a"]
    #[inline(always)]
    pub fn bt_lpck_div_a(&mut self) -> crate::FieldWriter<'_, BT_LPCK_DIV_FRAC_SPEC, 12, u16> {
        <crate::FieldWriter<'_, BT_LPCK_DIV_FRAC_SPEC, 12, u16>>::new(self, 12)
    }
    #[doc = "Bit 24 - Set 1 to select rtc-slow clock as rtc low power clock"]
    #[inline(always)]
    pub fn lpclk_sel_rtc_slow(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Set 1 to select 8m clock as rtc low power clock"]
    #[inline(always)]
    pub fn lpclk_sel_8m(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Set 1 to select xtal clock as rtc low power clock"]
    #[inline(always)]
    pub fn lpclk_sel_xtal(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Set 1 to select xtal32k clock as low power clock"]
    #[inline(always)]
    pub fn lpclk_sel_xtal32k(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_FRAC_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Set 1 to enable RTC low power clock"]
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
    const RESET_VALUE: u32 = 0x0200_1001;
}
