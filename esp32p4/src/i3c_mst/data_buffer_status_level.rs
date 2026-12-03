#[doc = "Register `DATA_BUFFER_STATUS_LEVEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:5 - Transmit Buffer Empty Level Value contains the number of empty locations in the transmit Buffer."]
    #[inline(always)]
    pub fn tx_data_buf_empty_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 16:21 - Receive Buffer Level value contains the number of valid data entries in the receive buffer."]
    #[inline(always)]
    pub fn rx_data_buf_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x3f) as u8)
    }
}
#[doc = "`DATA_BUFFER_STATUS_LEVEL` register"]
pub struct DATA_BUFFER_STATUS_LEVEL_SPEC;
unsafe impl crate::RegisterSpec for DATA_BUFFER_STATUS_LEVEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x20;
}
