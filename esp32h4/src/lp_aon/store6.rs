#[doc = "Register `STORE6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `STORE6` writer"]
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
    #[doc = "Bits 0:31 - store the software massege6 in always-on field"]
    #[inline(always)]
    pub fn lp_aon_store6(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - store the software massege6 in always-on field"]
    #[inline(always)]
    pub fn lp_aon_store6(&mut self) -> crate::FieldWriter<'_, STORE6_SPEC, 32, u32> {
        <crate::FieldWriter<'_, STORE6_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`STORE6` register"]
pub struct STORE6_SPEC;
unsafe impl crate::RegisterSpec for STORE6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
