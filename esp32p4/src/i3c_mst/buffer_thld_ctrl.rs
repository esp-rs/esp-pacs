#[doc = "Register `BUFFER_THLD_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BUFFER_THLD_CTRL` writer"]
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
    #[doc = "Bits 0:3 - Command Buffer Empty Threshold Value is used to control the number of empty locations(or greater) in the Command Buffer that trigger CMD_BUFFER_READY_STAT interrupt."]
    #[inline(always)]
    pub fn reg_cmd_buf_empty_thld(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 6:8 - Response Buffer Threshold Value is used to control the number of entries in the Response Buffer that trigger the RESP_READY_STAT_INTR."]
    #[inline(always)]
    pub fn reg_resp_buf_thld(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 12:14 - In-Band Interrupt Data Threshold Value . Every In Band Interrupt received by I3C controller generates an IBI status. This field controls the number of IBI data entries in the IBI buffer that trigger the IBI_DATA_THLD_STAT interrupt."]
    #[inline(always)]
    pub fn reg_ibi_data_buf_thld(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 18:20 - NA"]
    #[inline(always)]
    pub fn reg_ibi_status_buf_thld(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Command Buffer Empty Threshold Value is used to control the number of empty locations(or greater) in the Command Buffer that trigger CMD_BUFFER_READY_STAT interrupt."]
    #[inline(always)]
    pub fn reg_cmd_buf_empty_thld(&mut self) -> crate::FieldWriter<'_, BUFFER_THLD_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, BUFFER_THLD_CTRL_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 6:8 - Response Buffer Threshold Value is used to control the number of entries in the Response Buffer that trigger the RESP_READY_STAT_INTR."]
    #[inline(always)]
    pub fn reg_resp_buf_thld(&mut self) -> crate::FieldWriter<'_, BUFFER_THLD_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, BUFFER_THLD_CTRL_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 12:14 - In-Band Interrupt Data Threshold Value . Every In Band Interrupt received by I3C controller generates an IBI status. This field controls the number of IBI data entries in the IBI buffer that trigger the IBI_DATA_THLD_STAT interrupt."]
    #[inline(always)]
    pub fn reg_ibi_data_buf_thld(&mut self) -> crate::FieldWriter<'_, BUFFER_THLD_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, BUFFER_THLD_CTRL_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 18:20 - NA"]
    #[inline(always)]
    pub fn reg_ibi_status_buf_thld(&mut self) -> crate::FieldWriter<'_, BUFFER_THLD_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, BUFFER_THLD_CTRL_SPEC, 3>>::new(self, 18)
    }
}
#[doc = "`BUFFER_THLD_CTRL` register"]
pub struct BUFFER_THLD_CTRL_SPEC;
unsafe impl crate::RegisterSpec for BUFFER_THLD_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0004_1041;
}
