#[doc = "Register `IDSTS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IDSTS` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "DMAC FSM present state. 0: DMA_IDLE (idle state); 1: DMA_SUSPEND (suspend state); 2: DESC_RD (descriptor reading state); 3: DESC_CHK (descriptor checking state); 4: DMA_RD_REQ_WAIT (read-data request waiting state); 5: DMA_WR_REQ_WAIT (write-data request waiting state); 6: DMA_RD (data-read state); 7: DMA_WR (data-write state); 8: DESC_CLOSE (descriptor close state).\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FSM {
    #[doc = "0: DMA idle state."]
    DmaIdle      = 0,
    #[doc = "1: DMA suspend state."]
    DmaSuspend   = 1,
    #[doc = "2: Descriptor reading state."]
    DescRd       = 2,
    #[doc = "3: Descriptor checking state."]
    DescChk      = 3,
    #[doc = "4: Read-data request waiting state."]
    DmaRdReqWait = 4,
    #[doc = "5: Write-data request waiting state."]
    DmaWrReqWait = 5,
    #[doc = "6: Data-read state."]
    DmaRd        = 6,
    #[doc = "7: Data-write state."]
    DmaWr        = 7,
    #[doc = "8: Descriptor close state."]
    DescClose    = 8,
}
impl From<FSM> for u8 {
    #[inline(always)]
    fn from(variant: FSM) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FSM {
    type Ux = u8;
}
impl crate::IsEnum for FSM {}
impl crate::FieldReader<FSM> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FSM> {
        match self.bits {
            0 => Some(FSM::DmaIdle),
            1 => Some(FSM::DmaSuspend),
            2 => Some(FSM::DescRd),
            3 => Some(FSM::DescChk),
            4 => Some(FSM::DmaRdReqWait),
            5 => Some(FSM::DmaWrReqWait),
            6 => Some(FSM::DmaRd),
            7 => Some(FSM::DmaWr),
            8 => Some(FSM::DescClose),
            _ => None,
        }
    }
    #[doc = "DMA idle state."]
    #[inline(always)]
    pub fn is_dma_idle(&self) -> bool {
        *self == FSM::DmaIdle
    }
    #[doc = "DMA suspend state."]
    #[inline(always)]
    pub fn is_dma_suspend(&self) -> bool {
        *self == FSM::DmaSuspend
    }
    #[doc = "Descriptor reading state."]
    #[inline(always)]
    pub fn is_desc_rd(&self) -> bool {
        *self == FSM::DescRd
    }
    #[doc = "Descriptor checking state."]
    #[inline(always)]
    pub fn is_desc_chk(&self) -> bool {
        *self == FSM::DescChk
    }
    #[doc = "Read-data request waiting state."]
    #[inline(always)]
    pub fn is_dma_rd_req_wait(&self) -> bool {
        *self == FSM::DmaRdReqWait
    }
    #[doc = "Write-data request waiting state."]
    #[inline(always)]
    pub fn is_dma_wr_req_wait(&self) -> bool {
        *self == FSM::DmaWrReqWait
    }
    #[doc = "Data-read state."]
    #[inline(always)]
    pub fn is_dma_rd(&self) -> bool {
        *self == FSM::DmaRd
    }
    #[doc = "Data-write state."]
    #[inline(always)]
    pub fn is_dma_wr(&self) -> bool {
        *self == FSM::DmaWr
    }
    #[doc = "Descriptor close state."]
    #[inline(always)]
    pub fn is_desc_close(&self) -> bool {
        *self == FSM::DescClose
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 4, FSM>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "DMA idle state."]
    #[inline(always)]
    pub fn dma_idle(self) -> &'a mut REG::W {
        self.variant(FSM::DmaIdle)
    }
    #[doc = "DMA suspend state."]
    #[inline(always)]
    pub fn dma_suspend(self) -> &'a mut REG::W {
        self.variant(FSM::DmaSuspend)
    }
    #[doc = "Descriptor reading state."]
    #[inline(always)]
    pub fn desc_rd(self) -> &'a mut REG::W {
        self.variant(FSM::DescRd)
    }
    #[doc = "Descriptor checking state."]
    #[inline(always)]
    pub fn desc_chk(self) -> &'a mut REG::W {
        self.variant(FSM::DescChk)
    }
    #[doc = "Read-data request waiting state."]
    #[inline(always)]
    pub fn dma_rd_req_wait(self) -> &'a mut REG::W {
        self.variant(FSM::DmaRdReqWait)
    }
    #[doc = "Write-data request waiting state."]
    #[inline(always)]
    pub fn dma_wr_req_wait(self) -> &'a mut REG::W {
        self.variant(FSM::DmaWrReqWait)
    }
    #[doc = "Data-read state."]
    #[inline(always)]
    pub fn dma_rd(self) -> &'a mut REG::W {
        self.variant(FSM::DmaRd)
    }
    #[doc = "Data-write state."]
    #[inline(always)]
    pub fn dma_wr(self) -> &'a mut REG::W {
        self.variant(FSM::DmaWr)
    }
    #[doc = "Descriptor close state."]
    #[inline(always)]
    pub fn desc_close(self) -> &'a mut REG::W {
        self.variant(FSM::DescClose)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Transmit Interrupt. Indicates that data transmission is finished for a descriptor. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn ti(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Receive Interrupt. Indicates the completion of data reception for a descriptor. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn ri(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Fatal Bus Error Interrupt. Indicates that a Bus Error occurred (IDSTS\\[12:10\\]) . When this bit is set, the DMA disables all its bus accesses. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn fbe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Descriptor Unavailable Interrupt. This bit is set when the descriptor is unavailable due to OWNER bit = 0 (DES0\\[31\\] = 0). Writing 1 clears this bit."]
    #[inline(always)]
    pub fn du(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Card Error Summary. Indicates the status of the transaction to/from the card, also present in RINTSTS. Indicates the logical OR of the following bits: EBE : End Bit Error; RTO : Response Timeout/Boot Ack Timeout; RCRC : Response CRC; SBE : Start Bit Error; DRTO : Data Read Timeout/BDS timeout; DCRC : Data CRC for Receive; RE : Response Error. Writing 1 clears this bit. The abort condition of the IDMAC depends on the setting of this CES bit. If the CES bit is enabled, then the IDMAC aborts on a response error."]
    #[inline(always)]
    pub fn ces(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - Normal Interrupt Summary. Logical OR of the following: IDSTS\\[0\\] : Transmit Interrupt, IDSTS\\[1\\] : Receive Interrupt. Only unmasked bits affect this bit. This is a sticky bit and must be cleared each time a corresponding bit that causes NIS to be set is cleared. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn nis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Abnormal Interrupt Summary. Logical OR of the following: IDSTS\\[2\\] : Fatal Bus Interrupt, IDSTS\\[4\\] : DU bit Interrupt. Only unmasked bits affect this bit. This is a sticky bit and must be cleared each time a corresponding bit that causes AIS to be set is cleared. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn ais(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:12 - Fatal Bus Error Code. Indicates the type of error that caused a Bus Error. Valid only when the Fatal Bus Error bit IDSTS\\[2\\] is set. This field does not generate an interrupt. 001: Host Abort received during transmission; 010: Host Abort received during reception; Others: Reserved."]
    #[inline(always)]
    pub fn fbe_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 7) as u8)
    }
    #[doc = "Bits 13:16 - DMAC FSM present state. 0: DMA_IDLE (idle state); 1: DMA_SUSPEND (suspend state); 2: DESC_RD (descriptor reading state); 3: DESC_CHK (descriptor checking state); 4: DMA_RD_REQ_WAIT (read-data request waiting state); 5: DMA_WR_REQ_WAIT (write-data request waiting state); 6: DMA_RD (data-read state); 7: DMA_WR (data-write state); 8: DESC_CLOSE (descriptor close state)."]
    #[inline(always)]
    pub fn fsm(&self) -> crate::FieldReader<FSM> {
        <crate::FieldReader<FSM>>::new(((self.bits >> 13) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Transmit Interrupt. Indicates that data transmission is finished for a descriptor. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn ti(&mut self) -> crate::BitWriter<'_, IDSTS_SPEC> {
        <crate::BitWriter<'_, IDSTS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Receive Interrupt. Indicates the completion of data reception for a descriptor. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn ri(&mut self) -> crate::BitWriter<'_, IDSTS_SPEC> {
        <crate::BitWriter<'_, IDSTS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Fatal Bus Error Interrupt. Indicates that a Bus Error occurred (IDSTS\\[12:10\\]) . When this bit is set, the DMA disables all its bus accesses. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn fbe(&mut self) -> crate::BitWriter<'_, IDSTS_SPEC> {
        <crate::BitWriter<'_, IDSTS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - Descriptor Unavailable Interrupt. This bit is set when the descriptor is unavailable due to OWNER bit = 0 (DES0\\[31\\] = 0). Writing 1 clears this bit."]
    #[inline(always)]
    pub fn du(&mut self) -> crate::BitWriter<'_, IDSTS_SPEC> {
        <crate::BitWriter<'_, IDSTS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Card Error Summary. Indicates the status of the transaction to/from the card, also present in RINTSTS. Indicates the logical OR of the following bits: EBE : End Bit Error; RTO : Response Timeout/Boot Ack Timeout; RCRC : Response CRC; SBE : Start Bit Error; DRTO : Data Read Timeout/BDS timeout; DCRC : Data CRC for Receive; RE : Response Error. Writing 1 clears this bit. The abort condition of the IDMAC depends on the setting of this CES bit. If the CES bit is enabled, then the IDMAC aborts on a response error."]
    #[inline(always)]
    pub fn ces(&mut self) -> crate::BitWriter<'_, IDSTS_SPEC> {
        <crate::BitWriter<'_, IDSTS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 8 - Normal Interrupt Summary. Logical OR of the following: IDSTS\\[0\\] : Transmit Interrupt, IDSTS\\[1\\] : Receive Interrupt. Only unmasked bits affect this bit. This is a sticky bit and must be cleared each time a corresponding bit that causes NIS to be set is cleared. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn nis(&mut self) -> crate::BitWriter<'_, IDSTS_SPEC> {
        <crate::BitWriter<'_, IDSTS_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Abnormal Interrupt Summary. Logical OR of the following: IDSTS\\[2\\] : Fatal Bus Interrupt, IDSTS\\[4\\] : DU bit Interrupt. Only unmasked bits affect this bit. This is a sticky bit and must be cleared each time a corresponding bit that causes AIS to be set is cleared. Writing 1 clears this bit."]
    #[inline(always)]
    pub fn ais(&mut self) -> crate::BitWriter<'_, IDSTS_SPEC> {
        <crate::BitWriter<'_, IDSTS_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:12 - Fatal Bus Error Code. Indicates the type of error that caused a Bus Error. Valid only when the Fatal Bus Error bit IDSTS\\[2\\] is set. This field does not generate an interrupt. 001: Host Abort received during transmission; 010: Host Abort received during reception; Others: Reserved."]
    #[inline(always)]
    pub fn fbe_code(&mut self) -> crate::FieldWriter<'_, IDSTS_SPEC, 3> {
        <crate::FieldWriter<'_, IDSTS_SPEC, 3>>::new(self, 10)
    }
    #[doc = "Bits 13:16 - DMAC FSM present state. 0: DMA_IDLE (idle state); 1: DMA_SUSPEND (suspend state); 2: DESC_RD (descriptor reading state); 3: DESC_CHK (descriptor checking state); 4: DMA_RD_REQ_WAIT (read-data request waiting state); 5: DMA_WR_REQ_WAIT (write-data request waiting state); 6: DMA_RD (data-read state); 7: DMA_WR (data-write state); 8: DESC_CLOSE (descriptor close state)."]
    #[inline(always)]
    pub fn fsm(&mut self) -> crate::FieldWriter<'_, IDSTS_SPEC, 4, FSM> {
        <crate::FieldWriter<'_, IDSTS_SPEC, 4, FSM>>::new(self, 13)
    }
}
#[doc = "`IDSTS` register"]
pub struct IDSTS_SPEC;
unsafe impl crate::RegisterSpec for IDSTS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
