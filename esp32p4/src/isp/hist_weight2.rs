#[doc = "Register `HIST_WEIGHT2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HIST_WEIGHT2` writer"]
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
    #[doc = "Bits 0:7 - this field configures weight of subwindow 21"]
    #[inline(always)]
    pub fn hist_weight_21(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures weight of subwindow 20"]
    #[inline(always)]
    pub fn hist_weight_20(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures weight of subwindow 04"]
    #[inline(always)]
    pub fn hist_weight_14(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures weight of subwindow 13"]
    #[inline(always)]
    pub fn hist_weight_13(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - this field configures weight of subwindow 21"]
    #[inline(always)]
    pub fn hist_weight_21(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT2_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT2_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures weight of subwindow 20"]
    #[inline(always)]
    pub fn hist_weight_20(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT2_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT2_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures weight of subwindow 04"]
    #[inline(always)]
    pub fn hist_weight_14(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT2_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT2_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures weight of subwindow 13"]
    #[inline(always)]
    pub fn hist_weight_13(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT2_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT2_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`HIST_WEIGHT2` register"]
pub struct HIST_WEIGHT2_SPEC;
unsafe impl crate::RegisterSpec for HIST_WEIGHT2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0101_0101;
}
