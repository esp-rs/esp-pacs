#[doc = "Register `PAD_HOLD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_HOLD` writer"]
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
    #[doc = "Bit 0 - Sets the touch GPIO 0 to hold."]
    #[inline(always)]
    pub fn touch_pad0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Sets the touch GPIO 1 to hold."]
    #[inline(always)]
    pub fn touch_pad1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Sets the touch GPIO 2 to hold."]
    #[inline(always)]
    pub fn touch_pad2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Sets the touch GPIO 3 to hold."]
    #[inline(always)]
    pub fn touch_pad3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Sets the touch GPIO 4 to hold."]
    #[inline(always)]
    pub fn touch_pad4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Sets the touch GPIO 5 to hold."]
    #[inline(always)]
    pub fn touch_pad5(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Sets the touch GPIO 6 to hold."]
    #[inline(always)]
    pub fn touch_pad6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Sets the touch GPIO 7 to hold."]
    #[inline(always)]
    pub fn touch_pad7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Sets the touch GPIO 8 to hold."]
    #[inline(always)]
    pub fn touch_pad8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Sets the touch GPIO 9 to hold."]
    #[inline(always)]
    pub fn touch_pad9(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Sets the touch GPIO 10 to hold."]
    #[inline(always)]
    pub fn touch_pad10(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Sets the touch GPIO 11 to hold."]
    #[inline(always)]
    pub fn touch_pad11(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Sets the touch GPIO 12 to hold."]
    #[inline(always)]
    pub fn touch_pad12(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Sets the touch GPIO 13 to hold."]
    #[inline(always)]
    pub fn touch_pad13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Sets the touch GPIO 14 to hold."]
    #[inline(always)]
    pub fn touch_pad14(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Sets the x32p to hold."]
    #[inline(always)]
    pub fn x32p(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Sets the x32n to hold."]
    #[inline(always)]
    pub fn x32n(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Sets the pdac1 to hold."]
    #[inline(always)]
    pub fn pdac1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Sets the pdac2 to hold."]
    #[inline(always)]
    pub fn pdac2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Sets the RTG GPIO 19 to hold."]
    #[inline(always)]
    pub fn pad19(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Sets the RTG GPIO 20 to hold."]
    #[inline(always)]
    pub fn pad20(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Sets the RTG GPIO 21 to hold."]
    #[inline(always)]
    pub fn pad21(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Sets the touch GPIO 0 to hold."]
    #[inline(always)]
    pub fn touch_pad0(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Sets the touch GPIO 1 to hold."]
    #[inline(always)]
    pub fn touch_pad1(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Sets the touch GPIO 2 to hold."]
    #[inline(always)]
    pub fn touch_pad2(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Sets the touch GPIO 3 to hold."]
    #[inline(always)]
    pub fn touch_pad3(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Sets the touch GPIO 4 to hold."]
    #[inline(always)]
    pub fn touch_pad4(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Sets the touch GPIO 5 to hold."]
    #[inline(always)]
    pub fn touch_pad5(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Sets the touch GPIO 6 to hold."]
    #[inline(always)]
    pub fn touch_pad6(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Sets the touch GPIO 7 to hold."]
    #[inline(always)]
    pub fn touch_pad7(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Sets the touch GPIO 8 to hold."]
    #[inline(always)]
    pub fn touch_pad8(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Sets the touch GPIO 9 to hold."]
    #[inline(always)]
    pub fn touch_pad9(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Sets the touch GPIO 10 to hold."]
    #[inline(always)]
    pub fn touch_pad10(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Sets the touch GPIO 11 to hold."]
    #[inline(always)]
    pub fn touch_pad11(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Sets the touch GPIO 12 to hold."]
    #[inline(always)]
    pub fn touch_pad12(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Sets the touch GPIO 13 to hold."]
    #[inline(always)]
    pub fn touch_pad13(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Sets the touch GPIO 14 to hold."]
    #[inline(always)]
    pub fn touch_pad14(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Sets the x32p to hold."]
    #[inline(always)]
    pub fn x32p(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Sets the x32n to hold."]
    #[inline(always)]
    pub fn x32n(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Sets the pdac1 to hold."]
    #[inline(always)]
    pub fn pdac1(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Sets the pdac2 to hold."]
    #[inline(always)]
    pub fn pdac2(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Sets the RTG GPIO 19 to hold."]
    #[inline(always)]
    pub fn pad19(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Sets the RTG GPIO 20 to hold."]
    #[inline(always)]
    pub fn pad20(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Sets the RTG GPIO 21 to hold."]
    #[inline(always)]
    pub fn pad21(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 21)
    }
}
#[doc = "`PAD_HOLD` register"]
pub struct PAD_HOLD_SPEC;
unsafe impl crate::RegisterSpec for PAD_HOLD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
