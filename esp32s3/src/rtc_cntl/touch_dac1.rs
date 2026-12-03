#[doc = "Register `TOUCH_DAC1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_DAC1` writer"]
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
    #[doc = "Bits 17:19 - configure touch pad dac14"]
    #[inline(always)]
    pub fn touch_pad14_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:22 - configure touch pad dac13"]
    #[inline(always)]
    pub fn touch_pad13_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 23:25 - configure touch pad dac12"]
    #[inline(always)]
    pub fn touch_pad12_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bits 26:28 - configure touch pad dac11"]
    #[inline(always)]
    pub fn touch_pad11_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bits 29:31 - configure touch pad dac10"]
    #[inline(always)]
    pub fn touch_pad10_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 17:19 - configure touch pad dac14"]
    #[inline(always)]
    pub fn touch_pad14_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3>>::new(self, 17)
    }
    #[doc = "Bits 20:22 - configure touch pad dac13"]
    #[inline(always)]
    pub fn touch_pad13_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3>>::new(self, 20)
    }
    #[doc = "Bits 23:25 - configure touch pad dac12"]
    #[inline(always)]
    pub fn touch_pad12_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bits 26:28 - configure touch pad dac11"]
    #[inline(always)]
    pub fn touch_pad11_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3>>::new(self, 26)
    }
    #[doc = "Bits 29:31 - configure touch pad dac10"]
    #[inline(always)]
    pub fn touch_pad10_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC1_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`TOUCH_DAC1` register"]
pub struct TOUCH_DAC1_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_DAC1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
