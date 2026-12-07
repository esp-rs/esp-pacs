#[doc = "Register `NRXPD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u8,
}
#[doc = "Register `NRXPD_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u8,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u8 {
        self.bits
    }
    #[doc = "Bit 0 - Force Power Down for Demapper"]
    #[inline(always)]
    pub fn demap_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Force Power Up for Demapper"]
    #[inline(always)]
    pub fn demap_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Force Power Down for Viterbi Decoder"]
    #[inline(always)]
    pub fn vit_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Force Power Up for Viterbi Decoder"]
    #[inline(always)]
    pub fn vit_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Force Power Down for RX Rotation"]
    #[inline(always)]
    pub fn rx_rot_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Force Power Up for RX Rotation"]
    #[inline(always)]
    pub fn rx_rot_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Force Power Down for Channel Estimation"]
    #[inline(always)]
    pub fn chan_est_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Force Power Up for Channel Estimation"]
    #[inline(always)]
    pub fn chan_est_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u8) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Force Power Down for Demapper"]
    #[inline(always)]
    pub fn demap_force_pd(&mut self) -> crate::BitWriter<'_, NRXPD_CTRL_SPEC> {
        <crate::BitWriter<'_, NRXPD_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Force Power Up for Demapper"]
    #[inline(always)]
    pub fn demap_force_pu(&mut self) -> crate::BitWriter<'_, NRXPD_CTRL_SPEC> {
        <crate::BitWriter<'_, NRXPD_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Force Power Down for Viterbi Decoder"]
    #[inline(always)]
    pub fn vit_force_pd(&mut self) -> crate::BitWriter<'_, NRXPD_CTRL_SPEC> {
        <crate::BitWriter<'_, NRXPD_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Force Power Up for Viterbi Decoder"]
    #[inline(always)]
    pub fn vit_force_pu(&mut self) -> crate::BitWriter<'_, NRXPD_CTRL_SPEC> {
        <crate::BitWriter<'_, NRXPD_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Force Power Down for RX Rotation"]
    #[inline(always)]
    pub fn rx_rot_force_pd(&mut self) -> crate::BitWriter<'_, NRXPD_CTRL_SPEC> {
        <crate::BitWriter<'_, NRXPD_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Force Power Up for RX Rotation"]
    #[inline(always)]
    pub fn rx_rot_force_pu(&mut self) -> crate::BitWriter<'_, NRXPD_CTRL_SPEC> {
        <crate::BitWriter<'_, NRXPD_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Force Power Down for Channel Estimation"]
    #[inline(always)]
    pub fn chan_est_force_pd(&mut self) -> crate::BitWriter<'_, NRXPD_CTRL_SPEC> {
        <crate::BitWriter<'_, NRXPD_CTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Force Power Up for Channel Estimation"]
    #[inline(always)]
    pub fn chan_est_force_pu(&mut self) -> crate::BitWriter<'_, NRXPD_CTRL_SPEC> {
        <crate::BitWriter<'_, NRXPD_CTRL_SPEC>>::new(self, 7)
    }
}
#[doc = "`NRXPD_CTRL` register"]
pub struct NRXPD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for NRXPD_CTRL_SPEC {
    type Ux = u8;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
