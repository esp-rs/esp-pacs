#[doc = "Register `HIST_SEG2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HIST_SEG2` writer"]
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
    #[doc = "Bits 0:7 - this field configures threshold of histogram bin 11 and bin 12"]
    #[inline(always)]
    pub fn hist_seg_11_12(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures threshold of histogram bin 10 and bin 11"]
    #[inline(always)]
    pub fn hist_seg_10_11(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures threshold of histogram bin 9 and bin 10"]
    #[inline(always)]
    pub fn hist_seg_9_10(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures threshold of histogram bin 8 and bin 9"]
    #[inline(always)]
    pub fn hist_seg_8_9(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - this field configures threshold of histogram bin 11 and bin 12"]
    #[inline(always)]
    pub fn hist_seg_11_12(&mut self) -> crate::FieldWriter<'_, HIST_SEG2_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_SEG2_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures threshold of histogram bin 10 and bin 11"]
    #[inline(always)]
    pub fn hist_seg_10_11(&mut self) -> crate::FieldWriter<'_, HIST_SEG2_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_SEG2_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures threshold of histogram bin 9 and bin 10"]
    #[inline(always)]
    pub fn hist_seg_9_10(&mut self) -> crate::FieldWriter<'_, HIST_SEG2_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_SEG2_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures threshold of histogram bin 8 and bin 9"]
    #[inline(always)]
    pub fn hist_seg_8_9(&mut self) -> crate::FieldWriter<'_, HIST_SEG2_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_SEG2_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`HIST_SEG2` register"]
pub struct HIST_SEG2_SPEC;
unsafe impl crate::RegisterSpec for HIST_SEG2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x90a0_b0c0;
}
