#[doc = "Register `DMAOPERATION_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMAOPERATION_MODE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "These two bits control the threshold level of the MTL Receive FIFO. Transfer (request) to DMA starts when the frame size within the MTL Receive FIFO is larger than the threshold. 2'b00: 64， 2'b01: 32， 2'b10: 96， 2'b11: 128 .\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum RX_THRESH_CTRL {
    #[doc = "0: 64-byte receive threshold."]
    Bytes64  = 0,
    #[doc = "1: 32-byte receive threshold."]
    Bytes32  = 1,
    #[doc = "2: 96-byte receive threshold."]
    Bytes96  = 2,
    #[doc = "3: 128-byte receive threshold."]
    Bytes128 = 3,
}
impl From<RX_THRESH_CTRL> for u8 {
    #[inline(always)]
    fn from(variant: RX_THRESH_CTRL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for RX_THRESH_CTRL {
    type Ux = u8;
}
impl crate::IsEnum for RX_THRESH_CTRL {}
impl crate::FieldReader<RX_THRESH_CTRL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RX_THRESH_CTRL {
        match self.bits {
            0 => RX_THRESH_CTRL::Bytes64,
            1 => RX_THRESH_CTRL::Bytes32,
            2 => RX_THRESH_CTRL::Bytes96,
            3 => RX_THRESH_CTRL::Bytes128,
            _ => unreachable!(),
        }
    }
    #[doc = "64-byte receive threshold."]
    #[inline(always)]
    pub fn is_bytes64(&self) -> bool {
        *self == RX_THRESH_CTRL::Bytes64
    }
    #[doc = "32-byte receive threshold."]
    #[inline(always)]
    pub fn is_bytes32(&self) -> bool {
        *self == RX_THRESH_CTRL::Bytes32
    }
    #[doc = "96-byte receive threshold."]
    #[inline(always)]
    pub fn is_bytes96(&self) -> bool {
        *self == RX_THRESH_CTRL::Bytes96
    }
    #[doc = "128-byte receive threshold."]
    #[inline(always)]
    pub fn is_bytes128(&self) -> bool {
        *self == RX_THRESH_CTRL::Bytes128
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, RX_THRESH_CTRL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "64-byte receive threshold."]
    #[inline(always)]
    pub fn bytes64(self) -> &'a mut REG::W {
        self.variant(RX_THRESH_CTRL::Bytes64)
    }
    #[doc = "32-byte receive threshold."]
    #[inline(always)]
    pub fn bytes32(self) -> &'a mut REG::W {
        self.variant(RX_THRESH_CTRL::Bytes32)
    }
    #[doc = "96-byte receive threshold."]
    #[inline(always)]
    pub fn bytes96(self) -> &'a mut REG::W {
        self.variant(RX_THRESH_CTRL::Bytes96)
    }
    #[doc = "128-byte receive threshold."]
    #[inline(always)]
    pub fn bytes128(self) -> &'a mut REG::W {
        self.variant(RX_THRESH_CTRL::Bytes128)
    }
}
#[doc = "These bits control the threshold level of the MTL Transmit FIFO. Transmission starts when the frame size within the MTL Transmit FIFO is larger than the threshold. In addition full frames with a length less than the threshold are also transmitted. These bits are used only when Tx_Str_fwd is reset. 3'b000: 64 3'b001: 128 3'b010: 192 3'b011: 256 3'b100: 40 3'b101: 32 3'b110: 24 3'b111: 16 .\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum TX_THRESH_CTRL {
    #[doc = "0: 64-byte transmit threshold."]
    Bytes64  = 0,
    #[doc = "1: 128-byte transmit threshold."]
    Bytes128 = 1,
    #[doc = "2: 192-byte transmit threshold."]
    Bytes192 = 2,
    #[doc = "3: 256-byte transmit threshold."]
    Bytes256 = 3,
    #[doc = "4: 40-byte transmit threshold."]
    Bytes40  = 4,
    #[doc = "5: 32-byte transmit threshold."]
    Bytes32  = 5,
    #[doc = "6: 24-byte transmit threshold."]
    Bytes24  = 6,
    #[doc = "7: 16-byte transmit threshold."]
    Bytes16  = 7,
}
impl From<TX_THRESH_CTRL> for u8 {
    #[inline(always)]
    fn from(variant: TX_THRESH_CTRL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for TX_THRESH_CTRL {
    type Ux = u8;
}
impl crate::IsEnum for TX_THRESH_CTRL {}
impl crate::FieldReader<TX_THRESH_CTRL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TX_THRESH_CTRL {
        match self.bits {
            0 => TX_THRESH_CTRL::Bytes64,
            1 => TX_THRESH_CTRL::Bytes128,
            2 => TX_THRESH_CTRL::Bytes192,
            3 => TX_THRESH_CTRL::Bytes256,
            4 => TX_THRESH_CTRL::Bytes40,
            5 => TX_THRESH_CTRL::Bytes32,
            6 => TX_THRESH_CTRL::Bytes24,
            7 => TX_THRESH_CTRL::Bytes16,
            _ => unreachable!(),
        }
    }
    #[doc = "64-byte transmit threshold."]
    #[inline(always)]
    pub fn is_bytes64(&self) -> bool {
        *self == TX_THRESH_CTRL::Bytes64
    }
    #[doc = "128-byte transmit threshold."]
    #[inline(always)]
    pub fn is_bytes128(&self) -> bool {
        *self == TX_THRESH_CTRL::Bytes128
    }
    #[doc = "192-byte transmit threshold."]
    #[inline(always)]
    pub fn is_bytes192(&self) -> bool {
        *self == TX_THRESH_CTRL::Bytes192
    }
    #[doc = "256-byte transmit threshold."]
    #[inline(always)]
    pub fn is_bytes256(&self) -> bool {
        *self == TX_THRESH_CTRL::Bytes256
    }
    #[doc = "40-byte transmit threshold."]
    #[inline(always)]
    pub fn is_bytes40(&self) -> bool {
        *self == TX_THRESH_CTRL::Bytes40
    }
    #[doc = "32-byte transmit threshold."]
    #[inline(always)]
    pub fn is_bytes32(&self) -> bool {
        *self == TX_THRESH_CTRL::Bytes32
    }
    #[doc = "24-byte transmit threshold."]
    #[inline(always)]
    pub fn is_bytes24(&self) -> bool {
        *self == TX_THRESH_CTRL::Bytes24
    }
    #[doc = "16-byte transmit threshold."]
    #[inline(always)]
    pub fn is_bytes16(&self) -> bool {
        *self == TX_THRESH_CTRL::Bytes16
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, TX_THRESH_CTRL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "64-byte transmit threshold."]
    #[inline(always)]
    pub fn bytes64(self) -> &'a mut REG::W {
        self.variant(TX_THRESH_CTRL::Bytes64)
    }
    #[doc = "128-byte transmit threshold."]
    #[inline(always)]
    pub fn bytes128(self) -> &'a mut REG::W {
        self.variant(TX_THRESH_CTRL::Bytes128)
    }
    #[doc = "192-byte transmit threshold."]
    #[inline(always)]
    pub fn bytes192(self) -> &'a mut REG::W {
        self.variant(TX_THRESH_CTRL::Bytes192)
    }
    #[doc = "256-byte transmit threshold."]
    #[inline(always)]
    pub fn bytes256(self) -> &'a mut REG::W {
        self.variant(TX_THRESH_CTRL::Bytes256)
    }
    #[doc = "40-byte transmit threshold."]
    #[inline(always)]
    pub fn bytes40(self) -> &'a mut REG::W {
        self.variant(TX_THRESH_CTRL::Bytes40)
    }
    #[doc = "32-byte transmit threshold."]
    #[inline(always)]
    pub fn bytes32(self) -> &'a mut REG::W {
        self.variant(TX_THRESH_CTRL::Bytes32)
    }
    #[doc = "24-byte transmit threshold."]
    #[inline(always)]
    pub fn bytes24(self) -> &'a mut REG::W {
        self.variant(TX_THRESH_CTRL::Bytes24)
    }
    #[doc = "16-byte transmit threshold."]
    #[inline(always)]
    pub fn bytes16(self) -> &'a mut REG::W {
        self.variant(TX_THRESH_CTRL::Bytes16)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 1 - When this bit is set the Receive process is placed in the Running state. The DMA attempts to acquire the descriptor from the Receive list and processes the incoming frames.When this bit is cleared the Rx DMA operation is stopped after the transfer of the current frame."]
    #[inline(always)]
    pub fn start_stop_rx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - When this bit is set it instructs the DMA to process the second frame of the Transmit data even before the status for the first frame is obtained."]
    #[inline(always)]
    pub fn opt_second_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - These two bits control the threshold level of the MTL Receive FIFO. Transfer (request) to DMA starts when the frame size within the MTL Receive FIFO is larger than the threshold. 2'b00: 64， 2'b01: 32， 2'b10: 96， 2'b11: 128 ."]
    #[inline(always)]
    pub fn rx_thresh_ctrl(&self) -> crate::FieldReader<RX_THRESH_CTRL> {
        <crate::FieldReader<RX_THRESH_CTRL>>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - When set the MAC drops the received giant frames in the Rx FIFO that is frames that are larger than the computed giant frame limit."]
    #[inline(always)]
    pub fn drop_gfrm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - When set the Rx FIFO forwards Undersized frames (that is frames with no Error and length less than 64 bytes) including pad-bytes and CRC."]
    #[inline(always)]
    pub fn fwd_under_gf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - When this bit is reset the Rx FIFO drops frames with error status (CRC error collision error giant frame watchdog timeout or overflow)."]
    #[inline(always)]
    pub fn fwd_err_frame(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 13 - When this bit is set transmission is placed in the Running state and the DMA checks the Transmit List at the current position for a frame to be transmitted.When this bit is reset the transmission process is placed in the Stopped state after completing the transmission of the current frame."]
    #[inline(always)]
    pub fn start_stop_transmission_command(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:16 - These bits control the threshold level of the MTL Transmit FIFO. Transmission starts when the frame size within the MTL Transmit FIFO is larger than the threshold. In addition full frames with a length less than the threshold are also transmitted. These bits are used only when Tx_Str_fwd is reset. 3'b000: 64 3'b001: 128 3'b010: 192 3'b011: 256 3'b100: 40 3'b101: 32 3'b110: 24 3'b111: 16 ."]
    #[inline(always)]
    pub fn tx_thresh_ctrl(&self) -> crate::FieldReader<TX_THRESH_CTRL> {
        <crate::FieldReader<TX_THRESH_CTRL>>::new(((self.bits >> 14) & 7) as u8)
    }
    #[doc = "Bit 20 - When this bit is set the transmit FIFO controller logic is reset to its default values and thus all data in the Tx FIFO is lost or flushed. This bit is cleared internally when the flushing operation is complete."]
    #[inline(always)]
    pub fn flush_tx_fifo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - When this bit is set transmission starts when a full frame resides in the MTL Transmit FIFO. When this bit is set the Tx_Thresh_Ctrl values specified in Tx_Thresh_Ctrl are ignored."]
    #[inline(always)]
    pub fn tx_str_fwd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 24 - When this bit is set the Rx DMA does not flush any frames because of the unavailability of receive descriptors or buffers."]
    #[inline(always)]
    pub fn dis_flush_recv_frames(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - When this bit is set the MTL reads a frame from the Rx FIFO only after the complete frame has been written to it."]
    #[inline(always)]
    pub fn rx_store_forward(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - When this bit is set the MAC does not drop the frames which only have errors detected by the Receive Checksum engine.When this bit is reset all error frames are dropped if the Fwd_Err_Frame bit is reset."]
    #[inline(always)]
    pub fn dis_drop_tcpip_err_fram(&self) -> crate::BitReader {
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
    #[doc = "Bit 1 - When this bit is set the Receive process is placed in the Running state. The DMA attempts to acquire the descriptor from the Receive list and processes the incoming frames.When this bit is cleared the Rx DMA operation is stopped after the transfer of the current frame."]
    #[inline(always)]
    pub fn start_stop_rx(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - When this bit is set it instructs the DMA to process the second frame of the Transmit data even before the status for the first frame is obtained."]
    #[inline(always)]
    pub fn opt_second_frame(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - These two bits control the threshold level of the MTL Receive FIFO. Transfer (request) to DMA starts when the frame size within the MTL Receive FIFO is larger than the threshold. 2'b00: 64， 2'b01: 32， 2'b10: 96， 2'b11: 128 ."]
    #[inline(always)]
    pub fn rx_thresh_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, DMAOPERATION_MODE_SPEC, 2, RX_THRESH_CTRL, crate::Safe> {
        <crate::FieldWriter<'_, DMAOPERATION_MODE_SPEC, 2, RX_THRESH_CTRL, crate::Safe>>::new(
            self, 3,
        )
    }
    #[doc = "Bit 5 - When set the MAC drops the received giant frames in the Rx FIFO that is frames that are larger than the computed giant frame limit."]
    #[inline(always)]
    pub fn drop_gfrm(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - When set the Rx FIFO forwards Undersized frames (that is frames with no Error and length less than 64 bytes) including pad-bytes and CRC."]
    #[inline(always)]
    pub fn fwd_under_gf(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - When this bit is reset the Rx FIFO drops frames with error status (CRC error collision error giant frame watchdog timeout or overflow)."]
    #[inline(always)]
    pub fn fwd_err_frame(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 13 - When this bit is set transmission is placed in the Running state and the DMA checks the Transmit List at the current position for a frame to be transmitted.When this bit is reset the transmission process is placed in the Stopped state after completing the transmission of the current frame."]
    #[inline(always)]
    pub fn start_stop_transmission_command(
        &mut self,
    ) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:16 - These bits control the threshold level of the MTL Transmit FIFO. Transmission starts when the frame size within the MTL Transmit FIFO is larger than the threshold. In addition full frames with a length less than the threshold are also transmitted. These bits are used only when Tx_Str_fwd is reset. 3'b000: 64 3'b001: 128 3'b010: 192 3'b011: 256 3'b100: 40 3'b101: 32 3'b110: 24 3'b111: 16 ."]
    #[inline(always)]
    pub fn tx_thresh_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, DMAOPERATION_MODE_SPEC, 3, TX_THRESH_CTRL, crate::Safe> {
        <crate::FieldWriter<'_, DMAOPERATION_MODE_SPEC, 3, TX_THRESH_CTRL, crate::Safe>>::new(
            self, 14,
        )
    }
    #[doc = "Bit 20 - When this bit is set the transmit FIFO controller logic is reset to its default values and thus all data in the Tx FIFO is lost or flushed. This bit is cleared internally when the flushing operation is complete."]
    #[inline(always)]
    pub fn flush_tx_fifo(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - When this bit is set transmission starts when a full frame resides in the MTL Transmit FIFO. When this bit is set the Tx_Thresh_Ctrl values specified in Tx_Thresh_Ctrl are ignored."]
    #[inline(always)]
    pub fn tx_str_fwd(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 24 - When this bit is set the Rx DMA does not flush any frames because of the unavailability of receive descriptors or buffers."]
    #[inline(always)]
    pub fn dis_flush_recv_frames(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - When this bit is set the MTL reads a frame from the Rx FIFO only after the complete frame has been written to it."]
    #[inline(always)]
    pub fn rx_store_forward(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - When this bit is set the MAC does not drop the frames which only have errors detected by the Receive Checksum engine.When this bit is reset all error frames are dropped if the Fwd_Err_Frame bit is reset."]
    #[inline(always)]
    pub fn dis_drop_tcpip_err_fram(&mut self) -> crate::BitWriter<'_, DMAOPERATION_MODE_SPEC> {
        <crate::BitWriter<'_, DMAOPERATION_MODE_SPEC>>::new(self, 26)
    }
}
#[doc = "`DMAOPERATION_MODE` register"]
pub struct DMAOPERATION_MODE_SPEC;
unsafe impl crate::RegisterSpec for DMAOPERATION_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
