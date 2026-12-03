#[doc = "Register `CPLL_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPLL_CFG` writer"]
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
    #[doc = "Bits 0:2 - cpll dbias value"]
    #[inline(always)]
    pub fn cpll_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - cpll dchgp value"]
    #[inline(always)]
    pub fn cpll_dchgp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - cpll dr1 value"]
    #[inline(always)]
    pub fn cpll_dr1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11 - cpll dr3 value"]
    #[inline(always)]
    pub fn cpll_dr3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - cpll dbias value"]
    #[inline(always)]
    pub fn cpll_dbias(&mut self) -> crate::FieldWriter<'_, CPLL_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, CPLL_CFG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - cpll dchgp value"]
    #[inline(always)]
    pub fn cpll_dchgp(&mut self) -> crate::FieldWriter<'_, CPLL_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, CPLL_CFG_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - cpll dr1 value"]
    #[inline(always)]
    pub fn cpll_dr1(&mut self) -> crate::FieldWriter<'_, CPLL_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, CPLL_CFG_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:11 - cpll dr3 value"]
    #[inline(always)]
    pub fn cpll_dr3(&mut self) -> crate::FieldWriter<'_, CPLL_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, CPLL_CFG_SPEC, 3>>::new(self, 9)
    }
}
#[doc = "`CPLL_CFG` register"]
pub struct CPLL_CFG_SPEC;
unsafe impl crate::RegisterSpec for CPLL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
