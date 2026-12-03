#[doc = "Register `ADDR0HIGH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ADDR0HIGH` writer"]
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
    #[doc = "Bits 0:15 - MAC Address0 \\[47:32\\] This field contains the upper 16 bits _47:32_ of the first 6byte MAC address The MAC uses this field for filtering the received frames and inserting the MAC address in the Transmit Flow Control _Pause_ Frames"]
    #[inline(always)]
    pub fn address0_hi(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 31 - Address Enable This bit is always set to 1"]
    #[inline(always)]
    pub fn address_enable0(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:15 - MAC Address0 \\[47:32\\] This field contains the upper 16 bits _47:32_ of the first 6byte MAC address The MAC uses this field for filtering the received frames and inserting the MAC address in the Transmit Flow Control _Pause_ Frames"]
    #[inline(always)]
    pub fn address0_hi(&mut self) -> crate::FieldWriter<'_, ADDR0HIGH_SPEC, 16, u16> {
        <crate::FieldWriter<'_, ADDR0HIGH_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 31 - Address Enable This bit is always set to 1"]
    #[inline(always)]
    pub fn address_enable0(&mut self) -> crate::BitWriter<'_, ADDR0HIGH_SPEC> {
        <crate::BitWriter<'_, ADDR0HIGH_SPEC>>::new(self, 31)
    }
}
#[doc = "`ADDR0HIGH` register"]
pub struct ADDR0HIGH_SPEC;
unsafe impl crate::RegisterSpec for ADDR0HIGH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_ffff;
}
