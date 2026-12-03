#[doc = "Register `BLERFTESTCNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLERFTESTCNTL` writer"]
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
    #[doc = "Bits 0:8 - TX packet length in number of bytes"]
    #[inline(always)]
    pub fn txlength(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 11 - Enable TX packet count"]
    #[inline(always)]
    pub fn txpktcnten(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - TX packet payload source (0=Control Structure, 1=PRBS)"]
    #[inline(always)]
    pub fn txpldsrc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - PRBS payload type (0=PRBS9, 1=PRBS15)"]
    #[inline(always)]
    pub fn prbstype(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - TX packet payload length source (0=TXADVLEN, 1=BLERFTESTCNTL.TXLENGTH)"]
    #[inline(always)]
    pub fn txlengthsrc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Infinite TX packet"]
    #[inline(always)]
    pub fn infinitetx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 27 - Enable RX packet count"]
    #[inline(always)]
    pub fn rxpktcnten(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 31 - Infinite RX window"]
    #[inline(always)]
    pub fn infiniterx(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:8 - TX packet length in number of bytes"]
    #[inline(always)]
    pub fn txlength(&mut self) -> crate::FieldWriter<'_, BLERFTESTCNTL_SPEC, 9, u16> {
        <crate::FieldWriter<'_, BLERFTESTCNTL_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 11 - Enable TX packet count"]
    #[inline(always)]
    pub fn txpktcnten(&mut self) -> crate::BitWriter<'_, BLERFTESTCNTL_SPEC> {
        <crate::BitWriter<'_, BLERFTESTCNTL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - TX packet payload source (0=Control Structure, 1=PRBS)"]
    #[inline(always)]
    pub fn txpldsrc(&mut self) -> crate::BitWriter<'_, BLERFTESTCNTL_SPEC> {
        <crate::BitWriter<'_, BLERFTESTCNTL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - PRBS payload type (0=PRBS9, 1=PRBS15)"]
    #[inline(always)]
    pub fn prbstype(&mut self) -> crate::BitWriter<'_, BLERFTESTCNTL_SPEC> {
        <crate::BitWriter<'_, BLERFTESTCNTL_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - TX packet payload length source (0=TXADVLEN, 1=BLERFTESTCNTL.TXLENGTH)"]
    #[inline(always)]
    pub fn txlengthsrc(&mut self) -> crate::BitWriter<'_, BLERFTESTCNTL_SPEC> {
        <crate::BitWriter<'_, BLERFTESTCNTL_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Infinite TX packet"]
    #[inline(always)]
    pub fn infinitetx(&mut self) -> crate::BitWriter<'_, BLERFTESTCNTL_SPEC> {
        <crate::BitWriter<'_, BLERFTESTCNTL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 27 - Enable RX packet count"]
    #[inline(always)]
    pub fn rxpktcnten(&mut self) -> crate::BitWriter<'_, BLERFTESTCNTL_SPEC> {
        <crate::BitWriter<'_, BLERFTESTCNTL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 31 - Infinite RX window"]
    #[inline(always)]
    pub fn infiniterx(&mut self) -> crate::BitWriter<'_, BLERFTESTCNTL_SPEC> {
        <crate::BitWriter<'_, BLERFTESTCNTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`BLERFTESTCNTL` register"]
pub struct BLERFTESTCNTL_SPEC;
unsafe impl crate::RegisterSpec for BLERFTESTCNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
