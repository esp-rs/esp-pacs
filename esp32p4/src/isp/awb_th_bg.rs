#[doc = "Register `AWB_TH_BG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AWB_TH_BG` writer"]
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
    #[doc = "Bits 0:9 - this field configures lower threshold of b/g, 2bit integer and 8bit fraction"]
    #[inline(always)]
    pub fn awb_min_bg(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 16:25 - this field configures upper threshold of b/g, 2bit integer and 8bit fraction"]
    #[inline(always)]
    pub fn awb_max_bg(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - this field configures lower threshold of b/g, 2bit integer and 8bit fraction"]
    #[inline(always)]
    pub fn awb_min_bg(&mut self) -> crate::FieldWriter<'_, AWB_TH_BG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, AWB_TH_BG_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:25 - this field configures upper threshold of b/g, 2bit integer and 8bit fraction"]
    #[inline(always)]
    pub fn awb_max_bg(&mut self) -> crate::FieldWriter<'_, AWB_TH_BG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, AWB_TH_BG_SPEC, 10, u16>>::new(self, 16)
    }
}
#[doc = "`AWB_TH_BG` register"]
pub struct AWB_TH_BG_SPEC;
unsafe impl crate::RegisterSpec for AWB_TH_BG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03ff_0000;
}
