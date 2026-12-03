#[doc = "Register `HIST_WEIGHT3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HIST_WEIGHT3` writer"]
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
    #[doc = "Bits 0:7 - this field configures weight of subwindow 30"]
    #[inline(always)]
    pub fn hist_weight_30(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - this field configures weight of subwindow 24"]
    #[inline(always)]
    pub fn hist_weight_24(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures weight of subwindow 23"]
    #[inline(always)]
    pub fn hist_weight_23(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - this field configures weight of subwindow 22"]
    #[inline(always)]
    pub fn hist_weight_22(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:7 - this field configures weight of subwindow 30"]
    #[inline(always)]
    pub fn hist_weight_30(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT3_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT3_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - this field configures weight of subwindow 24"]
    #[inline(always)]
    pub fn hist_weight_24(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT3_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT3_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures weight of subwindow 23"]
    #[inline(always)]
    pub fn hist_weight_23(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT3_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT3_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - this field configures weight of subwindow 22"]
    #[inline(always)]
    pub fn hist_weight_22(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT3_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT3_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`HIST_WEIGHT3` register"]
pub struct HIST_WEIGHT3_SPEC;
unsafe impl crate::RegisterSpec for HIST_WEIGHT3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xe801_0101;
}
