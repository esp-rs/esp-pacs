#[doc = "Register `DBIAS_CHANNEL_SEL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DBIAS_CHANNEL_SEL0` writer"]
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
    #[doc = "Bits 4:10 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel3_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x7f) as u8)
    }
    #[doc = "Bits 11:17 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel2_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x7f) as u8)
    }
    #[doc = "Bits 18:24 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel1_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x7f) as u8)
    }
    #[doc = "Bits 25:31 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel0_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x7f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 4:10 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel3_sel(&mut self) -> crate::FieldWriter<'_, DBIAS_CHANNEL_SEL0_SPEC, 7> {
        <crate::FieldWriter<'_, DBIAS_CHANNEL_SEL0_SPEC, 7>>::new(self, 4)
    }
    #[doc = "Bits 11:17 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel2_sel(&mut self) -> crate::FieldWriter<'_, DBIAS_CHANNEL_SEL0_SPEC, 7> {
        <crate::FieldWriter<'_, DBIAS_CHANNEL_SEL0_SPEC, 7>>::new(self, 11)
    }
    #[doc = "Bits 18:24 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel1_sel(&mut self) -> crate::FieldWriter<'_, DBIAS_CHANNEL_SEL0_SPEC, 7> {
        <crate::FieldWriter<'_, DBIAS_CHANNEL_SEL0_SPEC, 7>>::new(self, 18)
    }
    #[doc = "Bits 25:31 - needs field desc"]
    #[inline(always)]
    pub fn dbias_channel0_sel(&mut self) -> crate::FieldWriter<'_, DBIAS_CHANNEL_SEL0_SPEC, 7> {
        <crate::FieldWriter<'_, DBIAS_CHANNEL_SEL0_SPEC, 7>>::new(self, 25)
    }
}
#[doc = "`DBIAS_CHANNEL_SEL0` register"]
pub struct DBIAS_CHANNEL_SEL0_SPEC;
unsafe impl crate::RegisterSpec for DBIAS_CHANNEL_SEL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8102_0400;
}
