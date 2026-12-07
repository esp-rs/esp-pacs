#[doc = "Register `DATA_BUFFER_THLD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DATA_BUFFER_THLD_CTRL` writer"]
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
    #[doc = "Bits 0:2 - Transmit Buffer Threshold Value. This field controls the number of empty locations in the Transmit FIFO that trigger the TX_THLD_STAT interrupt. Supports values: 000:2 001:4 010:8 011:16 100:31, else:31"]
    #[inline(always)]
    pub fn reg_tx_data_buf_thld(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Receive Buffer Threshold Value. This field controls the number of empty locations in the Receive FIFO that trigger the RX_THLD_STAT interrupt. Supports: 000:2 001:4 010:8 011:16 100:31, else:31"]
    #[inline(always)]
    pub fn reg_rx_data_buf_thld(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Transmit Buffer Threshold Value. This field controls the number of empty locations in the Transmit FIFO that trigger the TX_THLD_STAT interrupt. Supports values: 000:2 001:4 010:8 011:16 100:31, else:31"]
    #[inline(always)]
    pub fn reg_tx_data_buf_thld(
        &mut self,
    ) -> crate::FieldWriter<'_, DATA_BUFFER_THLD_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, DATA_BUFFER_THLD_CTRL_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - Receive Buffer Threshold Value. This field controls the number of empty locations in the Receive FIFO that trigger the RX_THLD_STAT interrupt. Supports: 000:2 001:4 010:8 011:16 100:31, else:31"]
    #[inline(always)]
    pub fn reg_rx_data_buf_thld(
        &mut self,
    ) -> crate::FieldWriter<'_, DATA_BUFFER_THLD_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, DATA_BUFFER_THLD_CTRL_SPEC, 3>>::new(self, 3)
    }
}
#[doc = "`DATA_BUFFER_THLD_CTRL` register"]
pub struct DATA_BUFFER_THLD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DATA_BUFFER_THLD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x09;
}
