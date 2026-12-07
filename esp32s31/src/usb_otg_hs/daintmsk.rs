#[doc = "Register `DAINTMSK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DAINTMSK` writer"]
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
    #[doc = "Bit 0 - IN Endpoint 0 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - IN Endpoint 1 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - IN Endpoint 2 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - IN Endpoint 3 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - IN Endpoint 4 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - IN Endpoint 5 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk5(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - IN Endpoint 6 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - IN Endpoint 7 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - IN Endpoint 8 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - IN Endpoint 9 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk9(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - IN Endpoint 10 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk10(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - IN Endpoint 11 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk11(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - IN Endpoint 12 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk12(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - IN Endpoint 13 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - IN Endpoint 14 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk14(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - IN Endpoint 15 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk15(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - OUT Endpoint 0 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - OUT Endpoint 1 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - OUT Endpoint 2 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - OUT Endpoint 3 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - OUT Endpoint 4 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - OUT Endpoint 5 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk5(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - OUT Endpoint 6 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - OUT Endpoint 7 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - OUT Endpoint 8 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - OUT Endpoint 9 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk9(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - OUT Endpoint 10 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk10(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - OUT Endpoint 11 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk11(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - OUT Endpoint 12 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk12(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - OUT Endpoint 13 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - OUT Endpoint 14 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk14(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - OUT Endpoint 15 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk15(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - IN Endpoint 0 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk0(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - IN Endpoint 1 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk1(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - IN Endpoint 2 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk2(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - IN Endpoint 3 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk3(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - IN Endpoint 4 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk4(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - IN Endpoint 5 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk5(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - IN Endpoint 6 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk6(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - IN Endpoint 7 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk7(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - IN Endpoint 8 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk8(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - IN Endpoint 9 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk9(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - IN Endpoint 10 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk10(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - IN Endpoint 11 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk11(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - IN Endpoint 12 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk12(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - IN Endpoint 13 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk13(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - IN Endpoint 14 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk14(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - IN Endpoint 15 Interrupt mask Bit"]
    #[inline(always)]
    pub fn inepmsk15(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - OUT Endpoint 0 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk0(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - OUT Endpoint 1 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk1(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - OUT Endpoint 2 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk2(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - OUT Endpoint 3 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk3(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - OUT Endpoint 4 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk4(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - OUT Endpoint 5 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk5(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - OUT Endpoint 6 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk6(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - OUT Endpoint 7 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk7(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - OUT Endpoint 8 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk8(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - OUT Endpoint 9 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk9(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - OUT Endpoint 10 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk10(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - OUT Endpoint 11 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk11(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - OUT Endpoint 12 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk12(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - OUT Endpoint 13 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk13(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - OUT Endpoint 14 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk14(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - OUT Endpoint 15 Interrupt mask Bit"]
    #[inline(always)]
    pub fn outepmsk15(&mut self) -> crate::BitWriter<'_, DAINTMSK_SPEC> {
        <crate::BitWriter<'_, DAINTMSK_SPEC>>::new(self, 31)
    }
}
#[doc = "`DAINTMSK` register"]
pub struct DAINTMSK_SPEC;
unsafe impl crate::RegisterSpec for DAINTMSK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
