#[doc = "Register `PSEUDO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PSEUDO` writer"]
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
    #[doc = "Bit 0 - This bit decides whether the pseudo round function is enable or not."]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:4 - Those bits decides the basic number of pseudo round number."]
    #[inline(always)]
    pub fn base(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 0x0f) as u8)
    }
    #[doc = "Bits 5:6 - Those bits decides the increment number of pseudo round number"]
    #[inline(always)]
    pub fn inc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
    #[doc = "Bits 7:9 - Those bits decides the update frequency of the pseudo-key."]
    #[inline(always)]
    pub fn rng_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This bit decides whether the pseudo round function is enable or not."]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, PSEUDO_SPEC> {
        <crate::BitWriter<'_, PSEUDO_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:4 - Those bits decides the basic number of pseudo round number."]
    #[inline(always)]
    pub fn base(&mut self) -> crate::FieldWriter<'_, PSEUDO_SPEC, 4> {
        <crate::FieldWriter<'_, PSEUDO_SPEC, 4>>::new(self, 1)
    }
    #[doc = "Bits 5:6 - Those bits decides the increment number of pseudo round number"]
    #[inline(always)]
    pub fn inc(&mut self) -> crate::FieldWriter<'_, PSEUDO_SPEC, 2> {
        <crate::FieldWriter<'_, PSEUDO_SPEC, 2>>::new(self, 5)
    }
    #[doc = "Bits 7:9 - Those bits decides the update frequency of the pseudo-key."]
    #[inline(always)]
    pub fn rng_cnt(&mut self) -> crate::FieldWriter<'_, PSEUDO_SPEC, 3> {
        <crate::FieldWriter<'_, PSEUDO_SPEC, 3>>::new(self, 7)
    }
}
#[doc = "`PSEUDO` register"]
pub struct PSEUDO_SPEC;
unsafe impl crate::RegisterSpec for PSEUDO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03c4;
}
