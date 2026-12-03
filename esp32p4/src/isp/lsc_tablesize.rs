#[doc = "Register `LSC_TABLESIZE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LSC_TABLESIZE` writer"]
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
    #[doc = "Bits 0:4 - this field configures lsc table size in x-direction"]
    #[inline(always)]
    pub fn lsc_xtablesize(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - this field configures lsc table size in x-direction"]
    #[inline(always)]
    pub fn lsc_xtablesize(&mut self) -> crate::FieldWriter<'_, LSC_TABLESIZE_SPEC, 5> {
        <crate::FieldWriter<'_, LSC_TABLESIZE_SPEC, 5>>::new(self, 0)
    }
}
#[doc = "`LSC_TABLESIZE` register"]
pub struct LSC_TABLESIZE_SPEC;
unsafe impl crate::RegisterSpec for LSC_TABLESIZE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1f;
}
