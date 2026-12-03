#[doc = "Register `BLC_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLC_CTRL1` writer"]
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
    #[doc = "Bits 0:10 - this field configures blc average calculation window top"]
    #[inline(always)]
    pub fn blc_window_top(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:21 - this field configures blc average calculation window left"]
    #[inline(always)]
    pub fn blc_window_left(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x07ff) as u16)
    }
    #[doc = "Bits 22:25 - this field configures blc average calculation window vnum"]
    #[inline(always)]
    pub fn blc_window_vnum(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bits 26:29 - this field configures blc average calculation window hnum"]
    #[inline(always)]
    pub fn blc_window_hnum(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x0f) as u8)
    }
    #[doc = "Bit 30 - this bit configures enable blc average input filter. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn blc_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - this field configures blc average calculation window top"]
    #[inline(always)]
    pub fn blc_window_top(&mut self) -> crate::FieldWriter<'_, BLC_CTRL1_SPEC, 11, u16> {
        <crate::FieldWriter<'_, BLC_CTRL1_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:21 - this field configures blc average calculation window left"]
    #[inline(always)]
    pub fn blc_window_left(&mut self) -> crate::FieldWriter<'_, BLC_CTRL1_SPEC, 11, u16> {
        <crate::FieldWriter<'_, BLC_CTRL1_SPEC, 11, u16>>::new(self, 11)
    }
    #[doc = "Bits 22:25 - this field configures blc average calculation window vnum"]
    #[inline(always)]
    pub fn blc_window_vnum(&mut self) -> crate::FieldWriter<'_, BLC_CTRL1_SPEC, 4> {
        <crate::FieldWriter<'_, BLC_CTRL1_SPEC, 4>>::new(self, 22)
    }
    #[doc = "Bits 26:29 - this field configures blc average calculation window hnum"]
    #[inline(always)]
    pub fn blc_window_hnum(&mut self) -> crate::FieldWriter<'_, BLC_CTRL1_SPEC, 4> {
        <crate::FieldWriter<'_, BLC_CTRL1_SPEC, 4>>::new(self, 26)
    }
    #[doc = "Bit 30 - this bit configures enable blc average input filter. 0: disable, 1: enable"]
    #[inline(always)]
    pub fn blc_filter_en(&mut self) -> crate::BitWriter<'_, BLC_CTRL1_SPEC> {
        <crate::BitWriter<'_, BLC_CTRL1_SPEC>>::new(self, 30)
    }
}
#[doc = "`BLC_CTRL1` register"]
pub struct BLC_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for BLC_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
