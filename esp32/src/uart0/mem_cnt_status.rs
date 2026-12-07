#[doc = "Register `MEM_CNT_STATUS` reader"]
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
    #[doc = "Bits 0:2 - Refer to the rxfifo_cnt's description."]
    #[inline(always)]
    pub fn rx_mem_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Refer to the txfifo_cnt's description."]
    #[inline(always)]
    pub fn tx_mem_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
}
#[doc = "`MEM_CNT_STATUS` register"]
pub struct MEM_CNT_STATUS_SPEC;
unsafe impl crate::RegisterSpec for MEM_CNT_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
