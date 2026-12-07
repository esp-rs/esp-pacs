#[doc = "Register `SEL_AG0_METRIC_RANGE0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG0_METRIC_RANGE0` writer"]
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
    #[doc = "Bits 0:15 - The x Upper limit of interval statistics for sel metric in sel agent"]
    #[inline(always)]
    pub fn cnt_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - The x Lower limit of interval statistics for sel metric in sel agent"]
    #[inline(always)]
    pub fn cnt_low(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - The x Upper limit of interval statistics for sel metric in sel agent"]
    #[inline(always)]
    pub fn cnt_high(&mut self) -> crate::FieldWriter<'_, SEL_AG0_METRIC_RANGE0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SEL_AG0_METRIC_RANGE0_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - The x Lower limit of interval statistics for sel metric in sel agent"]
    #[inline(always)]
    pub fn cnt_low(&mut self) -> crate::FieldWriter<'_, SEL_AG0_METRIC_RANGE0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SEL_AG0_METRIC_RANGE0_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SEL_AG0_METRIC_RANGE0` register"]
pub struct SEL_AG0_METRIC_RANGE0_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG0_METRIC_RANGE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
