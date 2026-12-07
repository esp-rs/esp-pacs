#[doc = "Register `ETM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ETM_CONF` writer"]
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
    #[doc = "Bits 0:13 - I2S ETM send x words event. When sending word number of reg_etm_tx_send_word_num\\[13:0\\], i2s will trigger an etm event."]
    #[inline(always)]
    pub fn etm_tx_send_word_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 14:27 - I2S ETM receive x words event. When receiving word number of reg_etm_rx_receive_word_num\\[13:0\\], i2s will trigger an etm event."]
    #[inline(always)]
    pub fn etm_rx_receive_word_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - I2S ETM send x words event. When sending word number of reg_etm_tx_send_word_num\\[13:0\\], i2s will trigger an etm event."]
    #[inline(always)]
    pub fn etm_tx_send_word_num(&mut self) -> crate::FieldWriter<'_, ETM_CONF_SPEC, 14, u16> {
        <crate::FieldWriter<'_, ETM_CONF_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 14:27 - I2S ETM receive x words event. When receiving word number of reg_etm_rx_receive_word_num\\[13:0\\], i2s will trigger an etm event."]
    #[inline(always)]
    pub fn etm_rx_receive_word_num(&mut self) -> crate::FieldWriter<'_, ETM_CONF_SPEC, 14, u16> {
        <crate::FieldWriter<'_, ETM_CONF_SPEC, 14, u16>>::new(self, 14)
    }
}
#[doc = "`ETM_CONF` register"]
pub struct ETM_CONF_SPEC;
unsafe impl crate::RegisterSpec for ETM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0010_0040;
}
