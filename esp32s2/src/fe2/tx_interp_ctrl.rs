#[doc = "Register `TX_INTERP_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_INTERP_CTRL` writer"]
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
    #[doc = "Bit 9 - Force Power Down field"]
    #[inline(always)]
    pub fn tx_inf_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Force Power Up field"]
    #[inline(always)]
    pub fn tx_inf_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 9 - Force Power Down field"]
    #[inline(always)]
    pub fn tx_inf_force_pd(&mut self) -> crate::BitWriter<'_, TX_INTERP_CTRL_SPEC> {
        <crate::BitWriter<'_, TX_INTERP_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Force Power Up field"]
    #[inline(always)]
    pub fn tx_inf_force_pu(&mut self) -> crate::BitWriter<'_, TX_INTERP_CTRL_SPEC> {
        <crate::BitWriter<'_, TX_INTERP_CTRL_SPEC>>::new(self, 10)
    }
}
#[doc = "`TX_INTERP_CTRL` register"]
pub struct TX_INTERP_CTRL_SPEC;
unsafe impl crate::RegisterSpec for TX_INTERP_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
