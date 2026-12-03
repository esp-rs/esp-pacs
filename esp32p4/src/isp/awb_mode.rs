#[doc = "Register `AWB_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AWB_MODE` writer"]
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
    #[doc = "Bits 0:1 - this field configures awb algo sel. 00: none sellected. 01: sel algo0. 10: sel algo1. 11: sel both algo0 and algo1"]
    #[inline(always)]
    pub fn awb_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 4 - this bit configures awb sample location, 0:before ccm, 1:after ccm"]
    #[inline(always)]
    pub fn awb_sample(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:1 - this field configures awb algo sel. 00: none sellected. 01: sel algo0. 10: sel algo1. 11: sel both algo0 and algo1"]
    #[inline(always)]
    pub fn awb_mode(&mut self) -> crate::FieldWriter<'_, AWB_MODE_SPEC, 2> {
        <crate::FieldWriter<'_, AWB_MODE_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 4 - this bit configures awb sample location, 0:before ccm, 1:after ccm"]
    #[inline(always)]
    pub fn awb_sample(&mut self) -> crate::BitWriter<'_, AWB_MODE_SPEC> {
        <crate::BitWriter<'_, AWB_MODE_SPEC>>::new(self, 4)
    }
}
#[doc = "`AWB_MODE` register"]
pub struct AWB_MODE_SPEC;
unsafe impl crate::RegisterSpec for AWB_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
