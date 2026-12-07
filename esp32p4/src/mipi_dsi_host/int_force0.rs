#[doc = "Register `INT_FORCE0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INT_FORCE0` writer"]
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
    pub fn force_ack_with_err_0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_5(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_7(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_8(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_9(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_10(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_11(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_12(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_13(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_14(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_15(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_3(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_4(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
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
    pub fn force_ack_with_err_0(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_1(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_2(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_3(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_4(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_5(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_6(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_7(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_8(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_9(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_10(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_11(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_12(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_13(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_14(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - NA"]
    #[inline(always)]
    pub fn force_ack_with_err_15(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_0(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_1(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_2(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_3(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - NA"]
    #[inline(always)]
    pub fn force_dphy_errors_4(&mut self) -> crate::BitWriter<'_, INT_FORCE0_SPEC> {
        <crate::BitWriter<'_, INT_FORCE0_SPEC>>::new(self, 20)
    }
}
#[doc = "`INT_FORCE0` register"]
pub struct INT_FORCE0_SPEC;
unsafe impl crate::RegisterSpec for INT_FORCE0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
