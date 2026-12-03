#[doc = "Register `CHNL0_INT_ST` reader"]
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
    #[doc = "Bit 0 - This is the status bit for reg_out_cnt_eof_int_raw when reg_out_cnt_eof_int_ena is set to 1."]
    #[inline(always)]
    pub fn chnl0_outcnt_eof_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This is the status bit for reg_outfifo_eof_int_raw when reg_outfifo_eof_int_ena is set to 1."]
    #[inline(always)]
    pub fn chnl0_outfifo_eof_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`CHNL0_INT_ST` register"]
pub struct CHNL0_INT_ST_SPEC;
unsafe impl crate::RegisterSpec for CHNL0_INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
