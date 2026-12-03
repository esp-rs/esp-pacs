#[doc = "Register `BF_SIGMA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BF_SIGMA` writer"]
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
    #[doc = "Bits 0:5 - this field configures the bayer denoising level, valid data from 2 to 20"]
    #[inline(always)]
    pub fn sigma(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - this field configures the bayer denoising level, valid data from 2 to 20"]
    #[inline(always)]
    pub fn sigma(&mut self) -> crate::FieldWriter<'_, BF_SIGMA_SPEC, 6> {
        <crate::FieldWriter<'_, BF_SIGMA_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`BF_SIGMA` register"]
pub struct BF_SIGMA_SPEC;
unsafe impl crate::RegisterSpec for BF_SIGMA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
