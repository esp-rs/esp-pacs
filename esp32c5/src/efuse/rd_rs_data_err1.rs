#[doc = "Register `RD_RS_DATA_ERR1` reader"]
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
    #[doc = "Bits 0:2 - Represents the error number of registers.\\\\The value of this signal means the number of error bytes in rd_key5_data"]
    #[inline(always)]
    pub fn rd_key5_data_err_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - Represents error status of register.\\\\0: Means no failure and that the data of rd_key5_data is reliable\\\\ 1: Means that programming rd_key5_data failed and the number of error bytes is over 6."]
    #[inline(always)]
    pub fn rd_key5_data_fail(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - Represents the error number of registers.\\\\The value of this signal means the number of error bytes in rd_sys_part2_data"]
    #[inline(always)]
    pub fn rd_sys_part2_data_err_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - Represents error status of register.\\\\0: Means no failure and that the data of rd_sys_part2_data is reliable\\\\ 1: Means that programming rd_sys_part2_data failed and the number of error bytes is over 6."]
    #[inline(always)]
    pub fn rd_sys_part2_data_fail(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
#[doc = "`RD_RS_DATA_ERR1` register"]
pub struct RD_RS_DATA_ERR1_SPEC;
unsafe impl crate::RegisterSpec for RD_RS_DATA_ERR1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
