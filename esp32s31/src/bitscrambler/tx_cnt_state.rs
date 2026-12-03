#[doc = "Register `TX_CNT_STATE` reader"]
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
    #[doc = "Bits 0:15 - read the tx counter a value"]
    #[inline(always)]
    pub fn rx_cnt_a_value(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - read the tx counter b value"]
    #[inline(always)]
    pub fn rx_cnt_b_value(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`TX_CNT_STATE` register"]
pub struct TX_CNT_STATE_SPEC;
unsafe impl crate::RegisterSpec for TX_CNT_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
