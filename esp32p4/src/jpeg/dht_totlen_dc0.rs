#[doc = "Register `DHT_TOTLEN_DC0` reader"]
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
    #[doc = "Bits 0:31 - write the numbers of 1~n codeword length sum from 1~16 of dc0 table"]
    #[inline(always)]
    pub fn dht_totlen_dc0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DHT_TOTLEN_DC0` register"]
pub struct DHT_TOTLEN_DC0_SPEC;
unsafe impl crate::RegisterSpec for DHT_TOTLEN_DC0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
