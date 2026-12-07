#[doc = "Register `ADDR_HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADDR_HIGH` writer"]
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
    #[doc = "Bits 0:15 - Higher two octets of the MAC address"]
    #[inline(always)]
    pub fn addr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - Is the cipher WEP104"]
    #[inline(always)]
    pub fn wep_104(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 18:20 - In use algorithm"]
    #[inline(always)]
    pub fn algorithm(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bit 21 - Is this a pairwise key"]
    #[inline(always)]
    pub fn pairwise_key(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Meaning unknown set to 1 for all algorithms"]
    #[inline(always)]
    pub fn unknown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Is this a group key"]
    #[inline(always)]
    pub fn group_key(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:25 - Index of the interface using the key"]
    #[inline(always)]
    pub fn interface_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bit 26 - Key length is 256 bits"]
    #[inline(always)]
    pub fn bits_256(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 30:31 - Protocol identifier of the key"]
    #[inline(always)]
    pub fn key_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Higher two octets of the MAC address"]
    #[inline(always)]
    pub fn addr(&mut self) -> crate::FieldWriter<'_, ADDR_HIGH_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ADDR_HIGH_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16 - Is the cipher WEP104"]
    #[inline(always)]
    pub fn wep_104(&mut self) -> crate::BitWriter<'_, ADDR_HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR_HIGH_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 18:20 - In use algorithm"]
    #[inline(always)]
    pub fn algorithm(&mut self) -> crate::FieldWriter<'_, ADDR_HIGH_SPEC, 3> {
        <crate::FieldWriter<'_, ADDR_HIGH_SPEC, 3>>::new(self, 18)
    }
    #[doc = "Bit 21 - Is this a pairwise key"]
    #[inline(always)]
    pub fn pairwise_key(&mut self) -> crate::BitWriter<'_, ADDR_HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR_HIGH_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Meaning unknown set to 1 for all algorithms"]
    #[inline(always)]
    pub fn unknown(&mut self) -> crate::BitWriter<'_, ADDR_HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR_HIGH_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Is this a group key"]
    #[inline(always)]
    pub fn group_key(&mut self) -> crate::BitWriter<'_, ADDR_HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR_HIGH_SPEC>>::new(self, 23)
    }
    #[doc = "Bits 24:25 - Index of the interface using the key"]
    #[inline(always)]
    pub fn interface_id(&mut self) -> crate::FieldWriter<'_, ADDR_HIGH_SPEC, 2> {
        <crate::FieldWriter<'_, ADDR_HIGH_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bit 26 - Key length is 256 bits"]
    #[inline(always)]
    pub fn bits_256(&mut self) -> crate::BitWriter<'_, ADDR_HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR_HIGH_SPEC>>::new(self, 26)
    }
    #[doc = "Bits 30:31 - Protocol identifier of the key"]
    #[inline(always)]
    pub fn key_id(&mut self) -> crate::FieldWriter<'_, ADDR_HIGH_SPEC, 2> {
        <crate::FieldWriter<'_, ADDR_HIGH_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`ADDR_HIGH` register"]
pub struct ADDR_HIGH_SPEC;
unsafe impl crate::RegisterSpec for ADDR_HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
