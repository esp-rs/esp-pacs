#[doc = "Register `TOUCH_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_CFG` writer"]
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
    #[doc = "Bits 23:24 - touch sensor bias current. Should have option to tie with BIAS_SLEEP(When BIAS_SLEEP this setting is available"]
    #[inline(always)]
    pub fn touch_dcur(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 3) as u8)
    }
    #[doc = "Bits 25:26 - touch sensor saw wave voltage range."]
    #[inline(always)]
    pub fn touch_drange(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 3) as u8)
    }
    #[doc = "Bits 27:28 - touch sensor saw wave bottom voltage."]
    #[inline(always)]
    pub fn touch_drefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bits 29:30 - touch sensor saw wave top voltage."]
    #[inline(always)]
    pub fn touch_drefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
    #[doc = "Bit 31 - touch sensor bias power on."]
    #[inline(always)]
    pub fn touch_xpd_bias(&self) -> crate::BitReader {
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
    #[doc = "Bits 23:24 - touch sensor bias current. Should have option to tie with BIAS_SLEEP(When BIAS_SLEEP this setting is available"]
    #[inline(always)]
    pub fn touch_dcur(&mut self) -> crate::FieldWriter<'_, TOUCH_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CFG_SPEC, 2>>::new(self, 23)
    }
    #[doc = "Bits 25:26 - touch sensor saw wave voltage range."]
    #[inline(always)]
    pub fn touch_drange(&mut self) -> crate::FieldWriter<'_, TOUCH_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CFG_SPEC, 2>>::new(self, 25)
    }
    #[doc = "Bits 27:28 - touch sensor saw wave bottom voltage."]
    #[inline(always)]
    pub fn touch_drefl(&mut self) -> crate::FieldWriter<'_, TOUCH_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CFG_SPEC, 2>>::new(self, 27)
    }
    #[doc = "Bits 29:30 - touch sensor saw wave top voltage."]
    #[inline(always)]
    pub fn touch_drefh(&mut self) -> crate::FieldWriter<'_, TOUCH_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_CFG_SPEC, 2>>::new(self, 29)
    }
    #[doc = "Bit 31 - touch sensor bias power on."]
    #[inline(always)]
    pub fn touch_xpd_bias(&mut self) -> crate::BitWriter<'_, TOUCH_CFG_SPEC> {
        <crate::BitWriter<'_, TOUCH_CFG_SPEC>>::new(self, 31)
    }
}
#[doc = "`TOUCH_CFG` register"]
pub struct TOUCH_CFG_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6600_0000;
}
