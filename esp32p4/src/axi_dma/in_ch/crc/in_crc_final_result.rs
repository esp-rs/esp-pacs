#[doc = "Register `IN_CRC_FINAL_RESULT` reader"]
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
    #[doc = "Bits 0:31 - This register is used to store result ch0 of rx"]
    #[inline(always)]
    pub fn in_crc_final_result(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`IN_CRC_FINAL_RESULT` register"]
pub struct IN_CRC_FINAL_RESULT_SPEC;
unsafe impl crate::RegisterSpec for IN_CRC_FINAL_RESULT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
