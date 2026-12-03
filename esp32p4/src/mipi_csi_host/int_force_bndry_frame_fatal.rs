#[doc = "Register `INT_FORCE_BNDRY_FRAME_FATAL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_FORCE_BNDRY_FRAME_FATAL` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc5(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc9(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc10(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc11(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc12(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc14(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc15(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc0(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc1(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc2(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc3(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc4(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc5(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc6(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc7(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc8(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc9(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc10(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc11(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc12(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc13(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc14(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn force_err_f_bndry_match_vc15(
        &mut self,
    ) -> crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC> {
        <crate::BitWriter<'_, INT_FORCE_BNDRY_FRAME_FATAL_SPEC>>::new(self, 15)
    }
}
#[doc = "`INT_FORCE_BNDRY_FRAME_FATAL` register"]
pub struct INT_FORCE_BNDRY_FRAME_FATAL_SPEC;
unsafe impl crate::RegisterSpec for INT_FORCE_BNDRY_FRAME_FATAL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
