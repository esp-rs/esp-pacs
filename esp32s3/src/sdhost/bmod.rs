#[doc = "Register `BMOD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BMOD` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Programmable Burst Length. These bits indicate the maximum number of beats to be performed in one IDMAC???Internal DMA Control???transaction. The IDMAC will always attempt to burst as specified in PBL each time it starts a burst transfer on the host bus. The permissible values are 1, 4, 8, 16, 32, 64, 128 and 256. This value is the mirror of MSIZE of FIFOTH register. In order to change this value, write the required value to FIFOTH register. This is an encode value as follows: 000: 1-byte transfer; 001: 4-byte transfer; 010: 8-byte transfer; 011: 16-byte transfer; 100: 32-byte transfer; 101: 64-byte transfer; 110: 128-byte transfer; 111: 256-byte transfer. PBL is a read-only value and is applicable only for data access, it does not apply to descriptor access.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BURST_SIZE {
    #[doc = "0: 1-byte transfer."]
    Bytes1   = 0,
    #[doc = "1: 4-byte transfer."]
    Bytes4   = 1,
    #[doc = "2: 8-byte transfer."]
    Bytes8   = 2,
    #[doc = "3: 16-byte transfer."]
    Bytes16  = 3,
    #[doc = "4: 32-byte transfer."]
    Bytes32  = 4,
    #[doc = "5: 64-byte transfer."]
    Bytes64  = 5,
    #[doc = "6: 128-byte transfer."]
    Bytes128 = 6,
    #[doc = "7: 256-byte transfer."]
    Bytes256 = 7,
}
impl From<BURST_SIZE> for u8 {
    #[inline(always)]
    fn from(variant: BURST_SIZE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BURST_SIZE {
    type Ux = u8;
}
impl crate::IsEnum for BURST_SIZE {}
impl crate::FieldReader<BURST_SIZE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BURST_SIZE {
        match self.bits {
            0 => BURST_SIZE::Bytes1,
            1 => BURST_SIZE::Bytes4,
            2 => BURST_SIZE::Bytes8,
            3 => BURST_SIZE::Bytes16,
            4 => BURST_SIZE::Bytes32,
            5 => BURST_SIZE::Bytes64,
            6 => BURST_SIZE::Bytes128,
            7 => BURST_SIZE::Bytes256,
            _ => unreachable!(),
        }
    }
    #[doc = "1-byte transfer."]
    #[inline(always)]
    pub fn is_bytes1(&self) -> bool {
        *self == BURST_SIZE::Bytes1
    }
    #[doc = "4-byte transfer."]
    #[inline(always)]
    pub fn is_bytes4(&self) -> bool {
        *self == BURST_SIZE::Bytes4
    }
    #[doc = "8-byte transfer."]
    #[inline(always)]
    pub fn is_bytes8(&self) -> bool {
        *self == BURST_SIZE::Bytes8
    }
    #[doc = "16-byte transfer."]
    #[inline(always)]
    pub fn is_bytes16(&self) -> bool {
        *self == BURST_SIZE::Bytes16
    }
    #[doc = "32-byte transfer."]
    #[inline(always)]
    pub fn is_bytes32(&self) -> bool {
        *self == BURST_SIZE::Bytes32
    }
    #[doc = "64-byte transfer."]
    #[inline(always)]
    pub fn is_bytes64(&self) -> bool {
        *self == BURST_SIZE::Bytes64
    }
    #[doc = "128-byte transfer."]
    #[inline(always)]
    pub fn is_bytes128(&self) -> bool {
        *self == BURST_SIZE::Bytes128
    }
    #[doc = "256-byte transfer."]
    #[inline(always)]
    pub fn is_bytes256(&self) -> bool {
        *self == BURST_SIZE::Bytes256
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, BURST_SIZE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "1-byte transfer."]
    #[inline(always)]
    pub fn bytes1(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes1)
    }
    #[doc = "4-byte transfer."]
    #[inline(always)]
    pub fn bytes4(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes4)
    }
    #[doc = "8-byte transfer."]
    #[inline(always)]
    pub fn bytes8(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes8)
    }
    #[doc = "16-byte transfer."]
    #[inline(always)]
    pub fn bytes16(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes16)
    }
    #[doc = "32-byte transfer."]
    #[inline(always)]
    pub fn bytes32(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes32)
    }
    #[doc = "64-byte transfer."]
    #[inline(always)]
    pub fn bytes64(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes64)
    }
    #[doc = "128-byte transfer."]
    #[inline(always)]
    pub fn bytes128(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes128)
    }
    #[doc = "256-byte transfer."]
    #[inline(always)]
    pub fn bytes256(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes256)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Software Reset. When set, the DMA Controller resets all its internal registers. It is automatically cleared after one clock cycle."]
    #[inline(always)]
    pub fn swr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Fixed Burst. Controls whether the AHB Master interface performs fixed burst transfers or not. When set, the AHB will use only SINGLE, INCR4, INCR8 or INCR16 during start of normal burst transfers. When reset, the AHB will use SINGLE and INCR burst transfer operations."]
    #[inline(always)]
    pub fn fb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 7 - IDMAC Enable. When set, the IDMAC is enabled."]
    #[inline(always)]
    pub fn de(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:10 - Programmable Burst Length. These bits indicate the maximum number of beats to be performed in one IDMAC???Internal DMA Control???transaction. The IDMAC will always attempt to burst as specified in PBL each time it starts a burst transfer on the host bus. The permissible values are 1, 4, 8, 16, 32, 64, 128 and 256. This value is the mirror of MSIZE of FIFOTH register. In order to change this value, write the required value to FIFOTH register. This is an encode value as follows: 000: 1-byte transfer; 001: 4-byte transfer; 010: 8-byte transfer; 011: 16-byte transfer; 100: 32-byte transfer; 101: 64-byte transfer; 110: 128-byte transfer; 111: 256-byte transfer. PBL is a read-only value and is applicable only for data access, it does not apply to descriptor access."]
    #[inline(always)]
    pub fn pbl(&self) -> crate::FieldReader<BURST_SIZE> {
        <crate::FieldReader<BURST_SIZE>>::new(((self.bits >> 8) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Software Reset. When set, the DMA Controller resets all its internal registers. It is automatically cleared after one clock cycle."]
    #[inline(always)]
    pub fn swr(&mut self) -> crate::BitWriter<'_, BMOD_SPEC> {
        <crate::BitWriter<'_, BMOD_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Fixed Burst. Controls whether the AHB Master interface performs fixed burst transfers or not. When set, the AHB will use only SINGLE, INCR4, INCR8 or INCR16 during start of normal burst transfers. When reset, the AHB will use SINGLE and INCR burst transfer operations."]
    #[inline(always)]
    pub fn fb(&mut self) -> crate::BitWriter<'_, BMOD_SPEC> {
        <crate::BitWriter<'_, BMOD_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 7 - IDMAC Enable. When set, the IDMAC is enabled."]
    #[inline(always)]
    pub fn de(&mut self) -> crate::BitWriter<'_, BMOD_SPEC> {
        <crate::BitWriter<'_, BMOD_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:10 - Programmable Burst Length. These bits indicate the maximum number of beats to be performed in one IDMAC???Internal DMA Control???transaction. The IDMAC will always attempt to burst as specified in PBL each time it starts a burst transfer on the host bus. The permissible values are 1, 4, 8, 16, 32, 64, 128 and 256. This value is the mirror of MSIZE of FIFOTH register. In order to change this value, write the required value to FIFOTH register. This is an encode value as follows: 000: 1-byte transfer; 001: 4-byte transfer; 010: 8-byte transfer; 011: 16-byte transfer; 100: 32-byte transfer; 101: 64-byte transfer; 110: 128-byte transfer; 111: 256-byte transfer. PBL is a read-only value and is applicable only for data access, it does not apply to descriptor access."]
    #[inline(always)]
    pub fn pbl(&mut self) -> crate::FieldWriter<'_, BMOD_SPEC, 3, BURST_SIZE, crate::Safe> {
        <crate::FieldWriter<'_, BMOD_SPEC, 3, BURST_SIZE, crate::Safe>>::new(self, 8)
    }
}
#[doc = "`BMOD` register"]
pub struct BMOD_SPEC;
unsafe impl crate::RegisterSpec for BMOD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
