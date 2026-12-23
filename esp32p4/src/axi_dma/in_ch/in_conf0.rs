#[doc = "Register `IN_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_CONF0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "3'b000-3'b100:burst length 8byte~128byte\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BURST_SIZE {
    #[doc = "0: 8-byte burst transfer."]
    Bytes8   = 0,
    #[doc = "1: 16-byte burst transfer."]
    Bytes16  = 1,
    #[doc = "2: 32-byte burst transfer."]
    Bytes32  = 2,
    #[doc = "3: 64-byte burst transfer."]
    Bytes64  = 3,
    #[doc = "4: 128-byte burst transfer."]
    Bytes128 = 4,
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
    pub const fn variant(&self) -> Option<BURST_SIZE> {
        match self.bits {
            0 => Some(BURST_SIZE::Bytes8),
            1 => Some(BURST_SIZE::Bytes16),
            2 => Some(BURST_SIZE::Bytes32),
            3 => Some(BURST_SIZE::Bytes64),
            4 => Some(BURST_SIZE::Bytes128),
            _ => None,
        }
    }
    #[doc = "8-byte burst transfer."]
    #[inline(always)]
    pub fn is_bytes8(&self) -> bool {
        *self == BURST_SIZE::Bytes8
    }
    #[doc = "16-byte burst transfer."]
    #[inline(always)]
    pub fn is_bytes16(&self) -> bool {
        *self == BURST_SIZE::Bytes16
    }
    #[doc = "32-byte burst transfer."]
    #[inline(always)]
    pub fn is_bytes32(&self) -> bool {
        *self == BURST_SIZE::Bytes32
    }
    #[doc = "64-byte burst transfer."]
    #[inline(always)]
    pub fn is_bytes64(&self) -> bool {
        *self == BURST_SIZE::Bytes64
    }
    #[doc = "128-byte burst transfer."]
    #[inline(always)]
    pub fn is_bytes128(&self) -> bool {
        *self == BURST_SIZE::Bytes128
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, BURST_SIZE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "8-byte burst transfer."]
    #[inline(always)]
    pub fn bytes8(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes8)
    }
    #[doc = "16-byte burst transfer."]
    #[inline(always)]
    pub fn bytes16(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes16)
    }
    #[doc = "32-byte burst transfer."]
    #[inline(always)]
    pub fn bytes32(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes32)
    }
    #[doc = "64-byte burst transfer."]
    #[inline(always)]
    pub fn bytes64(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes64)
    }
    #[doc = "128-byte burst transfer."]
    #[inline(always)]
    pub fn bytes128(self) -> &'a mut REG::W {
        self.variant(BURST_SIZE::Bytes128)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - This bit is used to reset AXI_DMA channel 0 Rx FSM and Rx FIFO pointer."]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reserved"]
    #[inline(always)]
    pub fn in_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit 1 to enable automatic transmitting data from memory to memory via AXI_DMA."]
    #[inline(always)]
    pub fn mem_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to 1 to enable etm control mode, dma Rx channel 0 is triggered by etm task."]
    #[inline(always)]
    pub fn in_etm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - 3'b000-3'b100:burst length 8byte~128byte"]
    #[inline(always)]
    pub fn in_burst_size_sel(&self) -> crate::FieldReader<BURST_SIZE> {
        <crate::FieldReader<BURST_SIZE>>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - 1:mean disable cmd of this ch0"]
    #[inline(always)]
    pub fn in_cmd_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - 1: mean access ecc or aes domain,0: mean not"]
    #[inline(always)]
    pub fn in_ecc_aec_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to 1 to enable INCR burst transfer for Rx channel 0 reading link descriptor when accessing internal SRAM."]
    #[inline(always)]
    pub fn indscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This bit is used to reset AXI_DMA channel 0 Rx FSM and Rx FIFO pointer."]
    #[inline(always)]
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - reserved"]
    #[inline(always)]
    pub fn in_loop_test(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit 1 to enable automatic transmitting data from memory to memory via AXI_DMA."]
    #[inline(always)]
    pub fn mem_trans_en(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to 1 to enable etm control mode, dma Rx channel 0 is triggered by etm task."]
    #[inline(always)]
    pub fn in_etm_en(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6 - 3'b000-3'b100:burst length 8byte~128byte"]
    #[inline(always)]
    pub fn in_burst_size_sel(&mut self) -> crate::FieldWriter<'_, IN_CONF0_SPEC, 3, BURST_SIZE> {
        <crate::FieldWriter<'_, IN_CONF0_SPEC, 3, BURST_SIZE>>::new(self, 4)
    }
    #[doc = "Bit 7 - 1:mean disable cmd of this ch0"]
    #[inline(always)]
    pub fn in_cmd_disable(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - 1: mean access ecc or aes domain,0: mean not"]
    #[inline(always)]
    pub fn in_ecc_aec_en(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to 1 to enable INCR burst transfer for Rx channel 0 reading link descriptor when accessing internal SRAM."]
    #[inline(always)]
    pub fn indscr_burst_en(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 9)
    }
}
#[doc = "`IN_CONF0` register"]
pub struct IN_CONF0_SPEC;
unsafe impl crate::RegisterSpec for IN_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
