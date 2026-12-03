#[doc = "Register `TOUCH_DAC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_DAC` writer"]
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
    #[doc = "Bits 2:4 - configure touch pad dac9"]
    #[inline(always)]
    pub fn touch_pad9_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bits 5:7 - configure touch pad dac8"]
    #[inline(always)]
    pub fn touch_pad8_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 7) as u8)
    }
    #[doc = "Bits 8:10 - configure touch pad dac7"]
    #[inline(always)]
    pub fn touch_pad7_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:13 - configure touch pad dac6"]
    #[inline(always)]
    pub fn touch_pad6_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bits 14:16 - configure touch pad dac5"]
    #[inline(always)]
    pub fn touch_pad5_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 7) as u8)
    }
    #[doc = "Bits 17:19 - configure touch pad dac4"]
    #[inline(always)]
    pub fn touch_pad4_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 7) as u8)
    }
    #[doc = "Bits 20:22 - configure touch pad dac3"]
    #[inline(always)]
    pub fn touch_pad3_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bits 23:25 - configure touch pad dac2"]
    #[inline(always)]
    pub fn touch_pad2_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 7) as u8)
    }
    #[doc = "Bits 26:28 - configure touch pad dac1"]
    #[inline(always)]
    pub fn touch_pad1_dac(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bits 29:31 - configure touch pad dac0"]
    #[inline(always)]
    pub fn touch_pad0_dac(&self) -> crate::FieldReader {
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
    #[doc = "Bits 2:4 - configure touch pad dac9"]
    #[inline(always)]
    pub fn touch_pad9_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bits 5:7 - configure touch pad dac8"]
    #[inline(always)]
    pub fn touch_pad8_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 5)
    }
    #[doc = "Bits 8:10 - configure touch pad dac7"]
    #[inline(always)]
    pub fn touch_pad7_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 8)
    }
    #[doc = "Bits 11:13 - configure touch pad dac6"]
    #[inline(always)]
    pub fn touch_pad6_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 11)
    }
    #[doc = "Bits 14:16 - configure touch pad dac5"]
    #[inline(always)]
    pub fn touch_pad5_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 14)
    }
    #[doc = "Bits 17:19 - configure touch pad dac4"]
    #[inline(always)]
    pub fn touch_pad4_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 17)
    }
    #[doc = "Bits 20:22 - configure touch pad dac3"]
    #[inline(always)]
    pub fn touch_pad3_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 20)
    }
    #[doc = "Bits 23:25 - configure touch pad dac2"]
    #[inline(always)]
    pub fn touch_pad2_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 23)
    }
    #[doc = "Bits 26:28 - configure touch pad dac1"]
    #[inline(always)]
    pub fn touch_pad1_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 26)
    }
    #[doc = "Bits 29:31 - configure touch pad dac0"]
    #[inline(always)]
    pub fn touch_pad0_dac(&mut self) -> crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_DAC_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`TOUCH_DAC` register"]
pub struct TOUCH_DAC_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_DAC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
