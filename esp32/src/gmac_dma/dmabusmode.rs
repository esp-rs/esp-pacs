#[doc = "Register `DMABUSMODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMABUSMODE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This bit specifies the arbitration scheme between the transmit and receive paths.1'b0: weighted round-robin with RX:TX or TX:RX priority specified in PR (bit\\[15:14\\]). 1'b1 Fixed priority (Rx priority to Tx).\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DMA_ARB_SCH {
    #[doc = "0: Round-robin arbitration between RX and TX."]
    RoundRobin    = 0,
    #[doc = "1: Fixed priority arbitration (RX has priority over TX)."]
    FixedPriority = 1,
}
impl From<DMA_ARB_SCH> for bool {
    #[inline(always)]
    fn from(variant: DMA_ARB_SCH) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<DMA_ARB_SCH> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DMA_ARB_SCH {
        match self.bits {
            false => DMA_ARB_SCH::RoundRobin,
            true => DMA_ARB_SCH::FixedPriority,
        }
    }
    #[doc = "Round-robin arbitration between RX and TX."]
    #[inline(always)]
    pub fn is_round_robin(&self) -> bool {
        *self == DMA_ARB_SCH::RoundRobin
    }
    #[doc = "Fixed priority arbitration (RX has priority over TX)."]
    #[inline(always)]
    pub fn is_fixed_priority(&self) -> bool {
        *self == DMA_ARB_SCH::FixedPriority
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, DMA_ARB_SCH>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Round-robin arbitration between RX and TX."]
    #[inline(always)]
    pub fn round_robin(self) -> &'a mut REG::W {
        self.variant(DMA_ARB_SCH::RoundRobin)
    }
    #[doc = "Fixed priority arbitration (RX has priority over TX)."]
    #[inline(always)]
    pub fn fixed_priority(self) -> &'a mut REG::W {
        self.variant(DMA_ARB_SCH::FixedPriority)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - When this bit is set the MAC DMA Controller resets the logic and all internal registers of the MAC. It is cleared automatically after the reset operation is complete in all of the ETH_MAC clock domains. Before reprogramming any register of the ETH_MAC you should read a zero (0) value in this bit."]
    #[inline(always)]
    pub fn sw_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This bit specifies the arbitration scheme between the transmit and receive paths.1'b0: weighted round-robin with RX:TX or TX:RX priority specified in PR (bit\\[15:14\\]). 1'b1 Fixed priority (Rx priority to Tx)."]
    #[inline(always)]
    pub fn dma_arb_sch(&self) -> crate::BitReader<DMA_ARB_SCH> {
        <crate::BitReader<DMA_ARB_SCH>>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:6 - This bit specifies the number of Word to skip between two unchained descriptors.The address skipping starts from the end of current descriptor to the start of next descriptor. When the DSL(DESC_SKIP_LEN) value is equal to zero the descriptor table is taken as contiguous by the DMA in Ring mode."]
    #[inline(always)]
    pub fn desc_skip_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x1f) as u8)
    }
    #[doc = "Bit 7 - When set the size of the alternate descriptor increases to 32 bytes."]
    #[inline(always)]
    pub fn alt_desc_size(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:13 - These bits indicate the maximum number of beats to be transferred in one DMA transaction. If the number of beats to be transferred is more than 32 then perform the following steps: 1. Set the PBLx8 mode 2. Set the PBL(PROG_BURST_LEN)."]
    #[inline(always)]
    pub fn prog_burst_len(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - These bits control the priority ratio in the weighted round-robin arbitration between the Rx DMA and Tx DMA. These bits are valid only when Bit 1 (DA) is reset. The priority ratio Rx:Tx represented by each bit: 2'b00 -- 1: 1 2'b01 -- 2: 0 2'b10 -- 3: 1 2'b11 -- 4: 1"]
    #[inline(always)]
    pub fn pri_ratio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bit 16 - This bit controls whether the AHB master interface performs fixed burst transfers or not. When set the AHB interface uses only SINGLE INCR4 INCR8 or INCR16 during start of the normal burst transfers. When reset the AHB interface uses SINGLE and INCR burst transfer Operations."]
    #[inline(always)]
    pub fn fixed_burst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:22 - This field indicates the maximum number of beats to be transferred in one Rx DMA transaction. This is the maximum value that is used in a single block Read or Write.The Rx DMA always attempts to burst as specified in the RPBL(RX_DMA_PBL) bit each time it starts a burst transfer on the host bus. You can program RPBL with values of 1 2 4 8 16 and 32. Any other value results in undefined behavior. This field is valid and applicable only when USP(USE_SEP_PBL) is set high."]
    #[inline(always)]
    pub fn rx_dma_pbl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x3f) as u8)
    }
    #[doc = "Bit 23 - When set high this bit configures the Rx DMA to use the value configured in Bits\\[22:17\\] as PBL. The PBL value in Bits\\[13:8\\] is applicable only to the Tx DMA operations. When reset to low the PBL value in Bits\\[13:8\\] is applicable for both DMA engines."]
    #[inline(always)]
    pub fn use_sep_pbl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - When set high this bit multiplies the programmed PBL value (Bits\\[22:17\\] and Bits\\[13:8\\]) eight times. Therefore the DMA transfers the data in 8 16 32 64 128 and 256 beats depending on the PBL value."]
    #[inline(always)]
    pub fn pblx8_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - When this bit is set high and the FIXED_BURST bit is 1 the AHB interface generates all bursts aligned to the start address LS bits. If the FIXED_BURST bit is 0 the first burst (accessing the start address of data buffer) is not aligned but subsequent bursts are aligned to the address."]
    #[inline(always)]
    pub fn dmaaddralibea(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - When this bit is set high and the FIXED_BURST bit is low the AHB master interface starts all bursts of a length more than 16 with INCR (undefined burst) whereas it reverts to fixed burst transfers (INCRx and SINGLE) for burst length of 16 and less."]
    #[inline(always)]
    pub fn dmamixedburst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - When this bit is set the MAC DMA Controller resets the logic and all internal registers of the MAC. It is cleared automatically after the reset operation is complete in all of the ETH_MAC clock domains. Before reprogramming any register of the ETH_MAC you should read a zero (0) value in this bit."]
    #[inline(always)]
    pub fn sw_rst(&mut self) -> crate::BitWriter<'_, DMABUSMODE_SPEC> {
        <crate::BitWriter<'_, DMABUSMODE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - This bit specifies the arbitration scheme between the transmit and receive paths.1'b0: weighted round-robin with RX:TX or TX:RX priority specified in PR (bit\\[15:14\\]). 1'b1 Fixed priority (Rx priority to Tx)."]
    #[inline(always)]
    pub fn dma_arb_sch(&mut self) -> crate::BitWriter<'_, DMABUSMODE_SPEC, DMA_ARB_SCH> {
        <crate::BitWriter<'_, DMABUSMODE_SPEC, DMA_ARB_SCH>>::new(self, 1)
    }
    #[doc = "Bits 2:6 - This bit specifies the number of Word to skip between two unchained descriptors.The address skipping starts from the end of current descriptor to the start of next descriptor. When the DSL(DESC_SKIP_LEN) value is equal to zero the descriptor table is taken as contiguous by the DMA in Ring mode."]
    #[inline(always)]
    pub fn desc_skip_len(&mut self) -> crate::FieldWriter<'_, DMABUSMODE_SPEC, 5> {
        <crate::FieldWriter<'_, DMABUSMODE_SPEC, 5>>::new(self, 2)
    }
    #[doc = "Bit 7 - When set the size of the alternate descriptor increases to 32 bytes."]
    #[inline(always)]
    pub fn alt_desc_size(&mut self) -> crate::BitWriter<'_, DMABUSMODE_SPEC> {
        <crate::BitWriter<'_, DMABUSMODE_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:13 - These bits indicate the maximum number of beats to be transferred in one DMA transaction. If the number of beats to be transferred is more than 32 then perform the following steps: 1. Set the PBLx8 mode 2. Set the PBL(PROG_BURST_LEN)."]
    #[inline(always)]
    pub fn prog_burst_len(&mut self) -> crate::FieldWriter<'_, DMABUSMODE_SPEC, 6> {
        <crate::FieldWriter<'_, DMABUSMODE_SPEC, 6>>::new(self, 8)
    }
    #[doc = "Bits 14:15 - These bits control the priority ratio in the weighted round-robin arbitration between the Rx DMA and Tx DMA. These bits are valid only when Bit 1 (DA) is reset. The priority ratio Rx:Tx represented by each bit: 2'b00 -- 1: 1 2'b01 -- 2: 0 2'b10 -- 3: 1 2'b11 -- 4: 1"]
    #[inline(always)]
    pub fn pri_ratio(&mut self) -> crate::FieldWriter<'_, DMABUSMODE_SPEC, 2> {
        <crate::FieldWriter<'_, DMABUSMODE_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bit 16 - This bit controls whether the AHB master interface performs fixed burst transfers or not. When set the AHB interface uses only SINGLE INCR4 INCR8 or INCR16 during start of the normal burst transfers. When reset the AHB interface uses SINGLE and INCR burst transfer Operations."]
    #[inline(always)]
    pub fn fixed_burst(&mut self) -> crate::BitWriter<'_, DMABUSMODE_SPEC> {
        <crate::BitWriter<'_, DMABUSMODE_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:22 - This field indicates the maximum number of beats to be transferred in one Rx DMA transaction. This is the maximum value that is used in a single block Read or Write.The Rx DMA always attempts to burst as specified in the RPBL(RX_DMA_PBL) bit each time it starts a burst transfer on the host bus. You can program RPBL with values of 1 2 4 8 16 and 32. Any other value results in undefined behavior. This field is valid and applicable only when USP(USE_SEP_PBL) is set high."]
    #[inline(always)]
    pub fn rx_dma_pbl(&mut self) -> crate::FieldWriter<'_, DMABUSMODE_SPEC, 6> {
        <crate::FieldWriter<'_, DMABUSMODE_SPEC, 6>>::new(self, 17)
    }
    #[doc = "Bit 23 - When set high this bit configures the Rx DMA to use the value configured in Bits\\[22:17\\] as PBL. The PBL value in Bits\\[13:8\\] is applicable only to the Tx DMA operations. When reset to low the PBL value in Bits\\[13:8\\] is applicable for both DMA engines."]
    #[inline(always)]
    pub fn use_sep_pbl(&mut self) -> crate::BitWriter<'_, DMABUSMODE_SPEC> {
        <crate::BitWriter<'_, DMABUSMODE_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - When set high this bit multiplies the programmed PBL value (Bits\\[22:17\\] and Bits\\[13:8\\]) eight times. Therefore the DMA transfers the data in 8 16 32 64 128 and 256 beats depending on the PBL value."]
    #[inline(always)]
    pub fn pblx8_mode(&mut self) -> crate::BitWriter<'_, DMABUSMODE_SPEC> {
        <crate::BitWriter<'_, DMABUSMODE_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - When this bit is set high and the FIXED_BURST bit is 1 the AHB interface generates all bursts aligned to the start address LS bits. If the FIXED_BURST bit is 0 the first burst (accessing the start address of data buffer) is not aligned but subsequent bursts are aligned to the address."]
    #[inline(always)]
    pub fn dmaaddralibea(&mut self) -> crate::BitWriter<'_, DMABUSMODE_SPEC> {
        <crate::BitWriter<'_, DMABUSMODE_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - When this bit is set high and the FIXED_BURST bit is low the AHB master interface starts all bursts of a length more than 16 with INCR (undefined burst) whereas it reverts to fixed burst transfers (INCRx and SINGLE) for burst length of 16 and less."]
    #[inline(always)]
    pub fn dmamixedburst(&mut self) -> crate::BitWriter<'_, DMABUSMODE_SPEC> {
        <crate::BitWriter<'_, DMABUSMODE_SPEC>>::new(self, 26)
    }
}
#[doc = "`DMABUSMODE` register"]
pub struct DMABUSMODE_SPEC;
unsafe impl crate::RegisterSpec for DMABUSMODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
