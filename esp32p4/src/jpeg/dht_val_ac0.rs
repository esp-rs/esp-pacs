#[doc = "Register `DHT_VAl_AC0` reader"]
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
    #[doc = "Bits 0:31 - write codeword corresponding huffman values of ac0 table"]
    #[inline(always)]
    pub fn dht_val_ac0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`DHT_VAl_AC0` register"]
pub struct DHT_VAL_AC0_SPEC;
unsafe impl crate::RegisterSpec for DHT_VAL_AC0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
