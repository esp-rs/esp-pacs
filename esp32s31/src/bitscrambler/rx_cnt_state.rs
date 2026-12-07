#[doc = "Register `RX_CNT_STATE` reader"]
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
    #[doc = "Bits 0:15 - read the rx counter a value"]
    #[inline(always)]
    pub fn tx_cnt_a_value(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - read the rx counter b value"]
    #[inline(always)]
    pub fn tx_cnt_b_value(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`RX_CNT_STATE` register"]
pub struct RX_CNT_STATE_SPEC;
unsafe impl crate::RegisterSpec for RX_CNT_STATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
