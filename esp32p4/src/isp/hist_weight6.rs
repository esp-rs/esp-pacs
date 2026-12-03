#[doc = "Register `HIST_WEIGHT6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HIST_WEIGHT6` writer"]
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
    #[doc = "Bits 0:7 - this field configures weight of subwindow 44"]
    #[inline(always)]
    pub fn hist_weight_44(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - this field configures weight of subwindow 44"]
    #[inline(always)]
    pub fn hist_weight_44(&mut self) -> crate::FieldWriter<'_, HIST_WEIGHT6_SPEC, 8> {
        <crate::FieldWriter<'_, HIST_WEIGHT6_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`HIST_WEIGHT6` register"]
pub struct HIST_WEIGHT6_SPEC;
unsafe impl crate::RegisterSpec for HIST_WEIGHT6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
