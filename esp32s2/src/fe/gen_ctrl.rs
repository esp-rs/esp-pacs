#[doc = "Register `GEN_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u8,
}
#[doc = "Register `GEN_CTRL` writer"]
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
    #[doc = "Bit 4 - Force Power Down for IQ Estimation"]
    #[inline(always)]
    pub fn iq_est_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Force Power Up for IQ Estimation"]
    #[inline(always)]
    pub fn iq_est_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u8) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 4 - Force Power Down for IQ Estimation"]
    #[inline(always)]
    pub fn iq_est_force_pd(&mut self) -> crate::BitWriter<'_, GEN_CTRL_SPEC> {
        <crate::BitWriter<'_, GEN_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Force Power Up for IQ Estimation"]
    #[inline(always)]
    pub fn iq_est_force_pu(&mut self) -> crate::BitWriter<'_, GEN_CTRL_SPEC> {
        <crate::BitWriter<'_, GEN_CTRL_SPEC>>::new(self, 5)
    }
}
#[doc = "`GEN_CTRL` register"]
pub struct GEN_CTRL_SPEC;
unsafe impl crate::RegisterSpec for GEN_CTRL_SPEC {
    type Ux = u8;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
