#[doc = "Register `DHT_CODEMIN_AC1` writer"]
pub type W = crate::W<DHT_CODEMIN_AC1_SPEC>;
#[doc = "Field `DHT_CODEMIN_AC1` writer - write the minimum codeword of code length from 1~16 of ac1 table. The codeword is left shifted to the MSB position of a 16bit word"]
pub type DHT_CODEMIN_AC1_W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for crate::generic::Reg<DHT_CODEMIN_AC1_SPEC> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bits 0:31 - write the minimum codeword of code length from 1~16 of ac1 table. The codeword is left shifted to the MSB position of a 16bit word"]
    #[inline(always)]
    pub fn dht_codemin_ac1(&mut self) -> DHT_CODEMIN_AC1_W<'_, DHT_CODEMIN_AC1_SPEC> {
        DHT_CODEMIN_AC1_W::new(self, 0)
    }
}
#[doc = "Trace and Debug registers\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dht_codemin_ac1::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DHT_CODEMIN_AC1_SPEC;
impl crate::RegisterSpec for DHT_CODEMIN_AC1_SPEC {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dht_codemin_ac1::W`](W) writer structure"]
impl crate::Writable for DHT_CODEMIN_AC1_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DHT_CODEMIN_AC1 to value 0"]
impl crate::Resettable for DHT_CODEMIN_AC1_SPEC {}
