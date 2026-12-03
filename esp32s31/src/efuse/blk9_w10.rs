#[doc = "Register `BLK9_W10` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLK9_W10` writer"]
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
    #[doc = "Bits 0:31 - OTP block9 word10 data."]
    #[inline(always)]
    pub fn block9_w10(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - OTP block9 word10 data."]
    #[inline(always)]
    pub fn block9_w10(&mut self) -> crate::FieldWriter<'_, BLK9_W10_SPEC, 32, u32> {
        <crate::FieldWriter<'_, BLK9_W10_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`BLK9_W10` register"]
pub struct BLK9_W10_SPEC;
unsafe impl crate::RegisterSpec for BLK9_W10_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
