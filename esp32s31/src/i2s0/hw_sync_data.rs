#[doc = "Register `HW_SYNC_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HW_SYNC_DATA` writer"]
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
    #[doc = "Bits 0:31 - Configure the i2s tx hardware sync supplementation data when I2S_TX_HW_SYNC_SUPPL_MODE is 1."]
    #[inline(always)]
    pub fn tx_hw_sync_suppl_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Configure the i2s tx hardware sync supplementation data when I2S_TX_HW_SYNC_SUPPL_MODE is 1."]
    #[inline(always)]
    pub fn tx_hw_sync_suppl_data(&mut self) -> crate::FieldWriter<'_, HW_SYNC_DATA_SPEC, 32, u32> {
        <crate::FieldWriter<'_, HW_SYNC_DATA_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`HW_SYNC_DATA` register"]
pub struct HW_SYNC_DATA_SPEC;
unsafe impl crate::RegisterSpec for HW_SYNC_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
