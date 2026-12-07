#[doc = "Register `DOEPINT0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DOEPINT0` writer"]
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
    #[doc = "Bit 0 - Transfer Completed Interrupt (XferCompl) Applies to IN and OUT endpoints. When Scatter/Gather DMA mode is enabled - For IN endpoint this field indicates that the requested data from the descriptor is moved from external system memory to internal FIFO. - For OUT endpoint this field indicates that the requested data from the internal FIFO is moved to external system memory. This interrupt is generated only when the corresponding endpoint descriptor is closed, and the IOC bit for the corresponding descriptor is Set. Note: In DMA mode, this bit must be set for the core to transfer SETUP data packets into memory. When Scatter/Gather DMA mode is disabled, this field indicates that the programmed transfer is complete on the AHB as well as on the USB, for this endpoint."]
    #[inline(always)]
    pub fn xfercompl(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Endpoint Disabled Interrupt (EPDisbld) Applies to IN and OUT endpoints. This bit indicates that the endpoint is disabled per the application's request."]
    #[inline(always)]
    pub fn epdisbld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - AHB Error (AHBErr) Applies to IN and OUT endpoints. This is generated only in Internal DMA mode when there is an AHB error during an AHB read/write. The application can read the corresponding endpoint DMA address register to get the error address."]
    #[inline(always)]
    pub fn ahberr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - SETUP Phase Done (SetUp) Applies to control OUT endpoints only. Indicates that the SETUP phase for the control endpoint is complete and no more back-to-back SETUP packets were received for the current control transfer. On this interrupt, the application can decode the received SETUP data packet."]
    #[inline(always)]
    pub fn setup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - OUT Token Received When Endpoint Disabled (OUTTknEPdis) Applies only to control OUT endpoints. Indicates that an OUT token was received when the endpoint was not yet enabled. This interrupt is asserted on the endpoint for which the OUT token was received."]
    #[inline(always)]
    pub fn outtknepdis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Status Phase Received for Control Write (StsPhseRcvd) This interrupt is valid only for Control OUT endpoints and only in Scatter Gather DMA mode. This interrupt is generated only after the core has transferred all the data that the host has sent during the data phase of a control write transfer, to the system memory buffer. The interrupt indicates to the application that the host has switched from data phase to the status phase of a Control Write transfer. The application can use this interrupt to ACK or STALL the Status phase, after it has decoded the data phase. This is applicable only in case of Scatter Gather DMA mode."]
    #[inline(always)]
    pub fn stsphsercvd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Back-to-Back SETUP Packets Received (Back2BackSETup) Applies to Control OUT endpoints only. This bit indicates that the core has received more than three back-to-back SETUP packets for this particular endpoint. For information about handling this interrupt,"]
    #[inline(always)]
    pub fn back2backsetup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8 - OUT Packet Error (OutPktErr) Applies to OUT endpoints Only This interrupt is valid only when thresholding is enabled. This interrupt is asserted when the core detects an overflow or a CRC error for non-Isochronous OUT packet."]
    #[inline(always)]
    pub fn outpkterr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - BNA (Buffer Not Available) Interrupt (BNAIntr) This bit is valid only when Scatter/Gather DMA mode is enabled. The core generates this interrupt when the descriptor accessed is not ready for the core to process, such as Host busy or DMA done."]
    #[inline(always)]
    pub fn bnaintr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11 - Packet Drop Status (PktDrpSts) This bit indicates to the application that an ISOC OUT packet has been dropped. This bit does not have an associated mask bit and does not generate an interrupt. Dependency: This bit is valid in non Scatter/Gather DMA mode when periodic transfer interrupt feature is selected."]
    #[inline(always)]
    pub fn pktdrpsts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NAK Interrupt (BbleErr) The core generates this interrupt when babble is received for the endpoint."]
    #[inline(always)]
    pub fn bbleerr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NAK Interrupt (NAKInterrupt) The core generates this interrupt when a NAK is transmitted or received by the device. In case of isochronous IN endpoints the interrupt gets generated when a zero length packet is transmitted due to un-availability of data in the TXFifo."]
    #[inline(always)]
    pub fn nakintrpt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NYET Interrupt (NYETIntrpt) The core generates this interrupt when a NYET response is transmitted for a non isochronous OUT endpoint."]
    #[inline(always)]
    pub fn nyetintrpt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Setup Packet Received Applicable for Control OUT Endpoints in only in the Buffer DMA Mode Set by the controller, this bit indicates that this buffer holds 8 bytes of setup data. There is only one Setup packet per buffer. On receiving a Setup packet, the controller closes the buffer and disables the corresponding endpoint. The application has to re-enable the endpoint to receive any OUT data for the Control Transfer and reprogram the buffer start address. Note: Because of the above behavior, the controller can receive any number of back to back setup packets and one buffer for every setup packet is used. - 1'b0: No Setup packet received - 1'b1: Setup packet received Reset: 1'b0"]
    #[inline(always)]
    pub fn stuppktrcvd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Transfer Completed Interrupt (XferCompl) Applies to IN and OUT endpoints. When Scatter/Gather DMA mode is enabled - For IN endpoint this field indicates that the requested data from the descriptor is moved from external system memory to internal FIFO. - For OUT endpoint this field indicates that the requested data from the internal FIFO is moved to external system memory. This interrupt is generated only when the corresponding endpoint descriptor is closed, and the IOC bit for the corresponding descriptor is Set. Note: In DMA mode, this bit must be set for the core to transfer SETUP data packets into memory. When Scatter/Gather DMA mode is disabled, this field indicates that the programmed transfer is complete on the AHB as well as on the USB, for this endpoint."]
    #[inline(always)]
    pub fn xfercompl(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Endpoint Disabled Interrupt (EPDisbld) Applies to IN and OUT endpoints. This bit indicates that the endpoint is disabled per the application's request."]
    #[inline(always)]
    pub fn epdisbld(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - AHB Error (AHBErr) Applies to IN and OUT endpoints. This is generated only in Internal DMA mode when there is an AHB error during an AHB read/write. The application can read the corresponding endpoint DMA address register to get the error address."]
    #[inline(always)]
    pub fn ahberr(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - SETUP Phase Done (SetUp) Applies to control OUT endpoints only. Indicates that the SETUP phase for the control endpoint is complete and no more back-to-back SETUP packets were received for the current control transfer. On this interrupt, the application can decode the received SETUP data packet."]
    #[inline(always)]
    pub fn setup(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - OUT Token Received When Endpoint Disabled (OUTTknEPdis) Applies only to control OUT endpoints. Indicates that an OUT token was received when the endpoint was not yet enabled. This interrupt is asserted on the endpoint for which the OUT token was received."]
    #[inline(always)]
    pub fn outtknepdis(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Status Phase Received for Control Write (StsPhseRcvd) This interrupt is valid only for Control OUT endpoints and only in Scatter Gather DMA mode. This interrupt is generated only after the core has transferred all the data that the host has sent during the data phase of a control write transfer, to the system memory buffer. The interrupt indicates to the application that the host has switched from data phase to the status phase of a Control Write transfer. The application can use this interrupt to ACK or STALL the Status phase, after it has decoded the data phase. This is applicable only in case of Scatter Gather DMA mode."]
    #[inline(always)]
    pub fn stsphsercvd(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Back-to-Back SETUP Packets Received (Back2BackSETup) Applies to Control OUT endpoints only. This bit indicates that the core has received more than three back-to-back SETUP packets for this particular endpoint. For information about handling this interrupt,"]
    #[inline(always)]
    pub fn back2backsetup(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 8 - OUT Packet Error (OutPktErr) Applies to OUT endpoints Only This interrupt is valid only when thresholding is enabled. This interrupt is asserted when the core detects an overflow or a CRC error for non-Isochronous OUT packet."]
    #[inline(always)]
    pub fn outpkterr(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - BNA (Buffer Not Available) Interrupt (BNAIntr) This bit is valid only when Scatter/Gather DMA mode is enabled. The core generates this interrupt when the descriptor accessed is not ready for the core to process, such as Host busy or DMA done."]
    #[inline(always)]
    pub fn bnaintr(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 11 - Packet Drop Status (PktDrpSts) This bit indicates to the application that an ISOC OUT packet has been dropped. This bit does not have an associated mask bit and does not generate an interrupt. Dependency: This bit is valid in non Scatter/Gather DMA mode when periodic transfer interrupt feature is selected."]
    #[inline(always)]
    pub fn pktdrpsts(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NAK Interrupt (BbleErr) The core generates this interrupt when babble is received for the endpoint."]
    #[inline(always)]
    pub fn bbleerr(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NAK Interrupt (NAKInterrupt) The core generates this interrupt when a NAK is transmitted or received by the device. In case of isochronous IN endpoints the interrupt gets generated when a zero length packet is transmitted due to un-availability of data in the TXFifo."]
    #[inline(always)]
    pub fn nakintrpt(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NYET Interrupt (NYETIntrpt) The core generates this interrupt when a NYET response is transmitted for a non isochronous OUT endpoint."]
    #[inline(always)]
    pub fn nyetintrpt(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Setup Packet Received Applicable for Control OUT Endpoints in only in the Buffer DMA Mode Set by the controller, this bit indicates that this buffer holds 8 bytes of setup data. There is only one Setup packet per buffer. On receiving a Setup packet, the controller closes the buffer and disables the corresponding endpoint. The application has to re-enable the endpoint to receive any OUT data for the Control Transfer and reprogram the buffer start address. Note: Because of the above behavior, the controller can receive any number of back to back setup packets and one buffer for every setup packet is used. - 1'b0: No Setup packet received - 1'b1: Setup packet received Reset: 1'b0"]
    #[inline(always)]
    pub fn stuppktrcvd(&mut self) -> crate::BitWriter<'_, DOEPINT0_SPEC> {
        <crate::BitWriter<'_, DOEPINT0_SPEC>>::new(self, 15)
    }
}
#[doc = "`DOEPINT0` register"]
pub struct DOEPINT0_SPEC;
unsafe impl crate::RegisterSpec for DOEPINT0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
