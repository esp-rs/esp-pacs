#[doc = "Register `DEACHINTMSK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEACHINTMSK` writer"]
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
    #[doc = "Bit 0 - IN EP0 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - IN EP1 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - IN EP2 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - IN EP3 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - IN EP4 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - IN EP5 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk5(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - IN EP6 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - IN EP7 Interrupt Mask Bits"]
    #[inline(always)]
    pub fn echinepmsk7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - IN EP8 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - IN EP9 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk9(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - IN EP10 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk10(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - IN EP11 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk11(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - IN EP12 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk12(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - IN EP13 Interrupt Mask Bits"]
    #[inline(always)]
    pub fn echinepmsk13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - IN EP14 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk14(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - IN EP15 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk15(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - OUT EP0 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - OUT EP1 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - OUT EP2 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - OUT EP3 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - OUT EP4 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - OUT EP5 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk5(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - OUT EP6 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - OUT EP7 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - OUT EP8 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - OUT EP9 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk9(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - OUT EP10 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk10(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - OUT EP11 Interrupt Mask Bits"]
    #[inline(always)]
    pub fn echoutepmsk11(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - OUT EP12 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk12(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - OUT EP13 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - OUT EP14 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk14(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - OUT EP15 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk15(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - IN EP0 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk0(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - IN EP1 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk1(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - IN EP2 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk2(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - IN EP3 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk3(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - IN EP4 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk4(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - IN EP5 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk5(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - IN EP6 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk6(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - IN EP7 Interrupt Mask Bits"]
    #[inline(always)]
    pub fn echinepmsk7(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - IN EP8 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk8(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - IN EP9 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk9(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - IN EP10 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk10(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - IN EP11 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk11(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - IN EP12 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk12(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - IN EP13 Interrupt Mask Bits"]
    #[inline(always)]
    pub fn echinepmsk13(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - IN EP14 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk14(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - IN EP15 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echinepmsk15(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - OUT EP0 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk0(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - OUT EP1 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk1(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - OUT EP2 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk2(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - OUT EP3 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk3(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - OUT EP4 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk4(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - OUT EP5 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk5(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - OUT EP6 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk6(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - OUT EP7 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk7(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - OUT EP8 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk8(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - OUT EP9 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk9(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - OUT EP10 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk10(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - OUT EP11 Interrupt Mask Bits"]
    #[inline(always)]
    pub fn echoutepmsk11(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - OUT EP12 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk12(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - OUT EP13 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk13(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - OUT EP14 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk14(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - OUT EP15 Interrupt Mask Bit"]
    #[inline(always)]
    pub fn echoutepmsk15(&mut self) -> crate::BitWriter<'_, DEACHINTMSK_SPEC> {
        <crate::BitWriter<'_, DEACHINTMSK_SPEC>>::new(self, 31)
    }
}
#[doc = "`DEACHINTMSK` register"]
pub struct DEACHINTMSK_SPEC;
unsafe impl crate::RegisterSpec for DEACHINTMSK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
