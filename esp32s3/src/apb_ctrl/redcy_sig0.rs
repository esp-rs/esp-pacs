#[doc = "Register `REDCY_SIG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REDCY_SIG0` writer"]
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
    #[doc = "Bits 0:30 - ******* Description ***********"]
    #[inline(always)]
    pub fn redcy_sig0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
    #[doc = "Bit 31 - ******* Description ***********"]
    #[inline(always)]
    pub fn redcy_andor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:30 - ******* Description ***********"]
    #[inline(always)]
    pub fn redcy_sig0(&mut self) -> crate::FieldWriter<'_, REDCY_SIG0_SPEC, 31, u32> {
        <crate::FieldWriter<'_, REDCY_SIG0_SPEC, 31, u32>>::new(self, 0)
    }
}
#[doc = "`REDCY_SIG0` register"]
pub struct REDCY_SIG0_SPEC;
unsafe impl crate::RegisterSpec for REDCY_SIG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
