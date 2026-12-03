#[doc = "Register `DHT_INFO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DHT_INFO` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3 - configure dht dc table 0 id"]
    #[inline(always)]
    pub fn dc0_dht_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - configure dht dc table 1 id"]
    #[inline(always)]
    pub fn dc1_dht_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - configure dht ac table 0 id"]
    #[inline(always)]
    pub fn ac0_dht_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - configure dht ac table 1 id"]
    #[inline(always)]
    pub fn ac1_dht_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - configure dht dc table 0 id"]
    #[inline(always)]
    pub fn dc0_dht_id(&mut self) -> crate::FieldWriter<'_, DHT_INFO_SPEC, 4> {
        <crate::FieldWriter<'_, DHT_INFO_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - configure dht dc table 1 id"]
    #[inline(always)]
    pub fn dc1_dht_id(&mut self) -> crate::FieldWriter<'_, DHT_INFO_SPEC, 4> {
        <crate::FieldWriter<'_, DHT_INFO_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - configure dht ac table 0 id"]
    #[inline(always)]
    pub fn ac0_dht_id(&mut self) -> crate::FieldWriter<'_, DHT_INFO_SPEC, 4> {
        <crate::FieldWriter<'_, DHT_INFO_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 12:15 - configure dht ac table 1 id"]
    #[inline(always)]
    pub fn ac1_dht_id(&mut self) -> crate::FieldWriter<'_, DHT_INFO_SPEC, 4> {
        <crate::FieldWriter<'_, DHT_INFO_SPEC, 4>>::new(self, 12)
    }
}
#[doc = "`DHT_INFO` register"]
pub struct DHT_INFO_SPEC;
unsafe impl crate::RegisterSpec for DHT_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1010;
}
