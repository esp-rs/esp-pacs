#[doc = "Register `HW_SYNC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HW_SYNC_CONF` writer"]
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
    #[doc = "Bit 0 - Configure whether enable i2s tx hardware sync function. 1: Enable. 0: Disable"]
    #[inline(always)]
    pub fn tx_hw_sync_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configure the i2s tx hardware sync supplementation mode. 1: Supplement the data configured in I2S_TX_HW_SYNC_SUPPL_DATA\\[31:0\\]. 0: Supplement the last data."]
    #[inline(always)]
    pub fn tx_hw_sync_suppl_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configure whether enable i2s tx hardware sync function. 1: Enable. 0: Disable"]
    #[inline(always)]
    pub fn tx_hw_sync_en(&mut self) -> crate::BitWriter<'_, HW_SYNC_CONF_SPEC> {
        <crate::BitWriter<'_, HW_SYNC_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configure the i2s tx hardware sync supplementation mode. 1: Supplement the data configured in I2S_TX_HW_SYNC_SUPPL_DATA\\[31:0\\]. 0: Supplement the last data."]
    #[inline(always)]
    pub fn tx_hw_sync_suppl_mode(&mut self) -> crate::BitWriter<'_, HW_SYNC_CONF_SPEC> {
        <crate::BitWriter<'_, HW_SYNC_CONF_SPEC>>::new(self, 1)
    }
}
#[doc = "`HW_SYNC_CONF` register"]
pub struct HW_SYNC_CONF_SPEC;
unsafe impl crate::RegisterSpec for HW_SYNC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
