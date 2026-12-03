#[doc = "Register `OUT_CRC_FINAL_RESULT_CH%s` reader"]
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
    #[doc = "Bits 0:31 - This register is used to store result ch0 of tx"]
    #[inline(always)]
    pub fn out_crc_final_result_ch(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`OUT_CRC_FINAL_RESULT_CH%s` register"]
pub struct OUT_CRC_FINAL_RESULT_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_CRC_FINAL_RESULT_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
