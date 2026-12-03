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
}
#[doc = "`DAINTMSK` register"]
pub struct DAINTMSK_SPEC;
unsafe impl crate::RegisterSpec for DAINTMSK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
