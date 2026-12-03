#[doc = "Register `INTMSK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTMSK` writer"]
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
    pub fn xfercomplmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn chhltdmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ahberrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn stallmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn nakmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn ackmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn nyetmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn xacterrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn bblerrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn frmovrunmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn datatglerrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn bnaintrmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn desc_lst_rollintrmsk(&self) -> crate::BitReader {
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
    pub fn xfercomplmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn chhltdmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ahberrmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn stallmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn nakmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn ackmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn nyetmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn xacterrmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn bblerrmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn frmovrunmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn datatglerrmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn bnaintrmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn desc_lst_rollintrmsk(&mut self) -> crate::BitWriter<'_, INTMSK_SPEC> {
        <crate::BitWriter<'_, INTMSK_SPEC>>::new(self, 13)
    }
}
#[doc = "`INTMSK` register"]
pub struct INTMSK_SPEC;
unsafe impl crate::RegisterSpec for INTMSK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
