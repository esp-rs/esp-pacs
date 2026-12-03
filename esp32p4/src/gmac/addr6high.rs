#[doc = "Register `ADDR6HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADDR6HIGH` writer"]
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
    #[doc = "Bits 0:15 - This field contains the upper 16 bits Bits\\[47:32\\] of the seventh 6-byte MAC Address."]
    #[inline(always)]
    pub fn mac_address6_hi(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 24:29 - These bits are mask control bits for comparison of each of the EMACADDR6 bytes. When set high the MAC does not compare the corresponding byte of received DA or SA with the contents of EMACADDR6 registers. Each bit controls the masking of the bytes as follows: Bit\\[29\\]: EMACADDR6 High \\[15:8\\]. Bit\\[28\\]: EMACADDR6 High \\[7:0\\]. Bit\\[27\\]: EMACADDR6 Low \\[31:24\\]. Bit\\[24\\]: EMACADDR6 Low \\[7:0\\].You can filter a group of addresses (known as group address filtering) by masking one or more bytes of the address."]
    #[inline(always)]
    pub fn mask_byte_control6(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x3f) as u8)
    }
    #[doc = "Bit 30 - When this bit is set the EMACADDR6\\[47:0\\] is used to compare with the SA fields of the received frame. When this bit is reset the EMACADDR6\\[47:0\\] is used to compare with the DA fields of the received frame."]
    #[inline(always)]
    pub fn source_address6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - When this bit is set the address filter module uses the seventh MAC address for perfect filtering. When this bit is reset the address filter module ignores the address for filtering."]
    #[inline(always)]
    pub fn address_enable6(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - This field contains the upper 16 bits Bits\\[47:32\\] of the seventh 6-byte MAC Address."]
    #[inline(always)]
    pub fn mac_address6_hi(&mut self) -> crate::FieldWriter<'_, ADDR6HIGH_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ADDR6HIGH_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 24:29 - These bits are mask control bits for comparison of each of the EMACADDR6 bytes. When set high the MAC does not compare the corresponding byte of received DA or SA with the contents of EMACADDR6 registers. Each bit controls the masking of the bytes as follows: Bit\\[29\\]: EMACADDR6 High \\[15:8\\]. Bit\\[28\\]: EMACADDR6 High \\[7:0\\]. Bit\\[27\\]: EMACADDR6 Low \\[31:24\\]. Bit\\[24\\]: EMACADDR6 Low \\[7:0\\].You can filter a group of addresses (known as group address filtering) by masking one or more bytes of the address."]
    #[inline(always)]
    pub fn mask_byte_control6(&mut self) -> crate::FieldWriter<'_, ADDR6HIGH_SPEC, 6> {
        <crate::FieldWriter<'_, ADDR6HIGH_SPEC, 6>>::new(self, 24)
    }
    #[doc = "Bit 30 - When this bit is set the EMACADDR6\\[47:0\\] is used to compare with the SA fields of the received frame. When this bit is reset the EMACADDR6\\[47:0\\] is used to compare with the DA fields of the received frame."]
    #[inline(always)]
    pub fn source_address6(&mut self) -> crate::BitWriter<'_, ADDR6HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR6HIGH_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - When this bit is set the address filter module uses the seventh MAC address for perfect filtering. When this bit is reset the address filter module ignores the address for filtering."]
    #[inline(always)]
    pub fn address_enable6(&mut self) -> crate::BitWriter<'_, ADDR6HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR6HIGH_SPEC>>::new(self, 31)
    }
}
#[doc = "`ADDR6HIGH` register"]
pub struct ADDR6HIGH_SPEC;
unsafe impl crate::RegisterSpec for ADDR6HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
