#[doc = "Register `GEN_FORCE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GEN_FORCE` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn cntuforce_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn a_cntuforce_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn b_cntuforce_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn a_nciforce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn a_nciforce_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn b_nciforce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn b_nciforce_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn cntuforce_upmethod(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 6> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:7"]
    #[inline(always)]
    pub fn a_cntuforce_mode(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9"]
    #[inline(always)]
    pub fn b_cntuforce_mode(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn a_nciforce(&mut self) -> crate::BitWriter<'_, GEN_FORCE_SPEC> {
        <crate::BitWriter<'_, GEN_FORCE_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn a_nciforce_mode(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn b_nciforce(&mut self) -> crate::BitWriter<'_, GEN_FORCE_SPEC> {
        <crate::BitWriter<'_, GEN_FORCE_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn b_nciforce_mode(&mut self) -> crate::FieldWriter<'_, GEN_FORCE_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_FORCE_SPEC, 2>>::new(self, 14)
    }
}
#[doc = "`GEN_FORCE` register"]
pub struct GEN_FORCE_SPEC;
unsafe impl crate::RegisterSpec for GEN_FORCE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x20;
}
