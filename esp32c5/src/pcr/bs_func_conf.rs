#[doc = "Register `BS_FUNC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BS_FUNC_CONF` writer"]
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
    #[doc = "Bit 23 - Set 0 to reset bs tx module"]
    #[inline(always)]
    pub fn bs_tx_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Set 0 to reset bs rx module"]
    #[inline(always)]
    pub fn bs_rx_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 23 - Set 0 to reset bs tx module"]
    #[inline(always)]
    pub fn bs_tx_rst_en(&mut self) -> crate::BitWriter<'_, BS_FUNC_CONF_SPEC> {
        <crate::BitWriter<'_, BS_FUNC_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Set 0 to reset bs rx module"]
    #[inline(always)]
    pub fn bs_rx_rst_en(&mut self) -> crate::BitWriter<'_, BS_FUNC_CONF_SPEC> {
        <crate::BitWriter<'_, BS_FUNC_CONF_SPEC>>::new(self, 24)
    }
}
#[doc = "`BS_FUNC_CONF` register"]
pub struct BS_FUNC_CONF_SPEC;
unsafe impl crate::RegisterSpec for BS_FUNC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
