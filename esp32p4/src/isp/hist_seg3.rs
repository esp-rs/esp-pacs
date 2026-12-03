#[doc = "Register `HIST_SEG3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HIST_SEG3` writer"]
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
    #[doc = "Bits 0:7 - this field configures threshold of histogram bin 14 and bin 15"]
    #[inline(always)]
    pub fn hist_seg_14_15(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures threshold of histogram bin 13 and bin 14"]
    #[inline(always)]
    pub fn hist_seg_13_14(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures threshold of histogram bin 12 and bin 13"]
    #[inline(always)]
    pub fn hist_seg_12_13(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - this field configures threshold of histogram bin 14 and bin 15"]
    #[inline(always)]
    pub fn hist_seg_14_15(&mut self) -> crate::FieldWriter<'_, HIST_SEG3_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_SEG3_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures threshold of histogram bin 13 and bin 14"]
    #[inline(always)]
    pub fn hist_seg_13_14(&mut self) -> crate::FieldWriter<'_, HIST_SEG3_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_SEG3_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures threshold of histogram bin 12 and bin 13"]
    #[inline(always)]
    pub fn hist_seg_12_13(&mut self) -> crate::FieldWriter<'_, HIST_SEG3_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_SEG3_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`HIST_SEG3` register"]
pub struct HIST_SEG3_SPEC;
unsafe impl crate::RegisterSpec for HIST_SEG3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00d0_e0f0;
}
