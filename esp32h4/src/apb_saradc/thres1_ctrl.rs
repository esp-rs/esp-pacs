#[doc = "Register `THRES1_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `THRES1_CTRL` writer"]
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
    #[doc = "Bits 0:3 - configure thres1 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_thres1_channel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 5:17 - saradc thres1 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres1_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0x1fff) as u16)
    }
    #[doc = "Bits 18:30 - saradc thres1 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres1_low(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 18) & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - configure thres1 to adc channel"]
    #[inline(always)]
    pub fn apb_saradc_thres1_channel(&mut self) -> crate::FieldWriter<'_, THRES1_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, THRES1_CTRL_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 5:17 - saradc thres1 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres1_high(&mut self) -> crate::FieldWriter<'_, THRES1_CTRL_SPEC, 13, u16> {
        <crate::FieldWriter<'_, THRES1_CTRL_SPEC, 13, u16>>::new(self, 5)
    }
    #[doc = "Bits 18:30 - saradc thres1 monitor thres"]
    #[inline(always)]
    pub fn apb_saradc_thres1_low(&mut self) -> crate::FieldWriter<'_, THRES1_CTRL_SPEC, 13, u16> {
        <crate::FieldWriter<'_, THRES1_CTRL_SPEC, 13, u16>>::new(self, 18)
    }
}
#[doc = "`THRES1_CTRL` register"]
pub struct THRES1_CTRL_SPEC;
unsafe impl crate::RegisterSpec for THRES1_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0003_ffed;
}
