#[doc = "Register `HCSPLT12` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HCSPLT12` writer"]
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
    #[doc = "Bits 0:6 - Port Address (PrtAddr) This field is the port number of the recipient transaction translator."]
    #[inline(always)]
    pub fn prtaddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Hub Address (HubAddr) This field holds the device address of the transaction translator's hub."]
    #[inline(always)]
    pub fn hubaddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x7f) as u8)
    }
    #[doc = "Bits 14:15 - Transaction Position (XactPos) This field is used to determine whether to send all, first, middle, or last payloads with each OUT transaction. - 2'b11: All. This is the entire data payload is of this transaction (which is less than or equal to 188 bytes). - 2'b10: Begin. This is the first data payload of this transaction (which is larger than 188 bytes). - 2'b00: Mid. This is the middle payload of this transaction (which is larger than 188 bytes). - 2'b01: End. This is the last payload of this transaction (which is larger than 188 bytes)."]
    #[inline(always)]
    pub fn xactpos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bit 16 - Do Complete Split (CompSplt) The application sets this field to request the OTG host to perform a complete split transaction."]
    #[inline(always)]
    pub fn compsplt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 31 - Split Enable (SpltEna) The application sets this field to indicate that this channel is enabled to perform split transactions."]
    #[inline(always)]
    pub fn spltena(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:6 - Port Address (PrtAddr) This field is the port number of the recipient transaction translator."]
    #[inline(always)]
    pub fn prtaddr(&mut self) -> crate::FieldWriter<'_, HCSPLT12_SPEC, 7> {
        <crate::FieldWriter<'_, HCSPLT12_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:13 - Hub Address (HubAddr) This field holds the device address of the transaction translator's hub."]
    #[inline(always)]
    pub fn hubaddr(&mut self) -> crate::FieldWriter<'_, HCSPLT12_SPEC, 7> {
        <crate::FieldWriter<'_, HCSPLT12_SPEC, 7>>::new(self, 7)
    }
    #[doc = "Bits 14:15 - Transaction Position (XactPos) This field is used to determine whether to send all, first, middle, or last payloads with each OUT transaction. - 2'b11: All. This is the entire data payload is of this transaction (which is less than or equal to 188 bytes). - 2'b10: Begin. This is the first data payload of this transaction (which is larger than 188 bytes). - 2'b00: Mid. This is the middle payload of this transaction (which is larger than 188 bytes). - 2'b01: End. This is the last payload of this transaction (which is larger than 188 bytes)."]
    #[inline(always)]
    pub fn xactpos(&mut self) -> crate::FieldWriter<'_, HCSPLT12_SPEC, 2> {
        <crate::FieldWriter<'_, HCSPLT12_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bit 16 - Do Complete Split (CompSplt) The application sets this field to request the OTG host to perform a complete split transaction."]
    #[inline(always)]
    pub fn compsplt(&mut self) -> crate::BitWriter<'_, HCSPLT12_SPEC> {
        <crate::BitWriter<'_, HCSPLT12_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 31 - Split Enable (SpltEna) The application sets this field to indicate that this channel is enabled to perform split transactions."]
    #[inline(always)]
    pub fn spltena(&mut self) -> crate::BitWriter<'_, HCSPLT12_SPEC> {
        <crate::BitWriter<'_, HCSPLT12_SPEC>>::new(self, 31)
    }
}
#[doc = "`HCSPLT12` register"]
pub struct HCSPLT12_SPEC;
unsafe impl crate::RegisterSpec for HCSPLT12_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
