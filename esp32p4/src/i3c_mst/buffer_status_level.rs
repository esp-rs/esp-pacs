#[doc = "Register `BUFFER_STATUS_LEVEL` reader"]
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
    #[doc = "Bits 0:4 - Command Buffer Empty Locations contains the number of empty locations in the command buffer."]
    #[inline(always)]
    pub fn cmd_buf_empty_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 8:11 - Response Buffer Level Value contains the number of valid data entries in the response buffer."]
    #[inline(always)]
    pub fn resp_buf_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - IBI Buffer Level Value contains the number of valid entries in the IBI Buffer. This is field is used in master mode."]
    #[inline(always)]
    pub fn ibi_data_buf_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - IBI Buffer Status Count contains the number of IBI status entries in the IBI Buffer. This field is used in master mode."]
    #[inline(always)]
    pub fn ibi_status_buf_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
#[doc = "`BUFFER_STATUS_LEVEL` register"]
pub struct BUFFER_STATUS_LEVEL_SPEC;
unsafe impl crate::RegisterSpec for BUFFER_STATUS_LEVEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x10;
}
