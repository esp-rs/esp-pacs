#[doc = "Register `INT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn xfercompl(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn chhltd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ahberr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn stall(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn nack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn ack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn nyet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn xacterr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn bblerr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn frmovrun(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn datatglerr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn bnaintr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn xcs_xact_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn desc_lst_rollintr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn xfercompl(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn chhltd(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ahberr(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn stall(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn nack(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn ack(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn nyet(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn xacterr(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn bblerr(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn frmovrun(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn datatglerr(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn bnaintr(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn xcs_xact_err(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn desc_lst_rollintr(&mut self) -> crate::BitWriter1C<'_, INT_SPEC> {
        <crate::BitWriter1C<'_, INT_SPEC>>::new(self, 13)
    }
}
#[doc = "`INT` register"]
pub struct INT_SPEC;
unsafe impl crate::RegisterSpec for INT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0x3fff;
}
