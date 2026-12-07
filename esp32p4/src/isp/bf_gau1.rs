#[doc = "Register `BF_GAU1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BF_GAU1` writer"]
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
    #[doc = "Bits 0:3 - this field configures index 22 of gausian template"]
    #[inline(always)]
    pub fn gau_template22(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - this field configures index 22 of gausian template"]
    #[inline(always)]
    pub fn gau_template22(&mut self) -> crate::FieldWriter<'_, BF_GAU1_SPEC, 4> {
        <crate::FieldWriter<'_, BF_GAU1_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`BF_GAU1` register"]
pub struct BF_GAU1_SPEC;
unsafe impl crate::RegisterSpec for BF_GAU1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
