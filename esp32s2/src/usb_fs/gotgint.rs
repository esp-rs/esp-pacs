#[doc = "Register `GOTGINT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GOTGINT` writer"]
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
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn sesenddet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn sesreqsucstschng(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hstnegsucstschng(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn hstnegdet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn adevtoutchg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn dbncedone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn sesenddet(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn sesreqsucstschng(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hstnegsucstschng(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn hstnegdet(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn adevtoutchg(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn dbncedone(&mut self) -> crate::BitWriter<'_, GOTGINT_SPEC> {
        <crate::BitWriter<'_, GOTGINT_SPEC>>::new(self, 19)
    }
}
#[doc = "`GOTGINT` register"]
pub struct GOTGINT_SPEC;
unsafe impl crate::RegisterSpec for GOTGINT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
