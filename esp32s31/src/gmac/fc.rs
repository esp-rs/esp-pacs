#[doc = "Register `FC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FC` writer"]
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
    #[doc = "Bit 0 - Flow Control Busy or Backpressure Activate This bit initiates a Pause frame in the fullduplex mode and activates the backpressure function in the halfduplex mode if the TFE bit is set In the fullduplex mode, this bit should be read as 1'b0 before writing to the Flow Control register To initiate a Pause frame, the Application must set this bit to 1'b1 During a transfer of the Control Frame, this bit continues to be set to signify that a frame transmission is in progress After the completion of Pause frame transmission, the MAC resets this bit to 1'b0 The Flow Control register should not be written to until this bit is cleared In the halfduplex mode, when this bit is set _and TFE is set_, then backpressure is asserted by the MAC During backpressure, when the MAC receives a new frame, the transmitter starts sending a JAM pattern resulting in a collision This control register bit is logically ORed with the mti_flowctrl_i input signal for the backpressure function When the MAC is configured for the fullduplex mode, the BPA is automatically disabled"]
    #[inline(always)]
    pub fn fcb_bpa(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Transmit Flow Control Enable In the fullduplex mode, when this bit is set, the MAC enables the flow control operation to transmit Pause frames When this bit is reset, the flow control operation in the MAC is disabled, and the MAC does not transmit any Pause frames In the halfduplex mode, when this bit is set, the MAC enables the backpressure operation When this bit is reset, the backpressure feature is disabled"]
    #[inline(always)]
    pub fn tfe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Receive Flow Control Enable When this bit is set, the MAC decodes the received Pause frame and disables its transmitter for a specified _Pause_ time When this bit is reset, the decode function of the Pause frame is disabled"]
    #[inline(always)]
    pub fn receive_flow_ctrl_e(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Unicast Pause Frame Detect A pause frame is processed when it has the unique multicast address specified in the IEEE Std 8023 When this bit is set, the MAC can also detect Pause frames with unicast address of the station This unicast address should be as specified in the MAC Address0 High Register and MAC Address0 Low Register When this bit is reset, the MAC only detects Pause frames with unique multicast address Note: The MAC does not process a Pause frame if the multicast address of received frame is different from the unique multicast address"]
    #[inline(always)]
    pub fn up(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - Pause Low Threshold This field configures the threshold of the Pause timer at which the input flow control signal mti_flowctrl_i _or sbd_flowctrl_i_ is checked for automatic retransmission of the Pause frame The threshold values should be always less than the Pause Time configured in Bits\\[31:16\\] For example, if PT = 100H _256 slottimes_, and PLT = 01, then a second Pause frame is automatically transmitted if the mti_flowctrl_i signal is asserted at 228 _256 28_ slot times after the first Pause frame is transmitted The following list provides the threshold values for different values: 00: The threshold is Pause time minus 4 slot times _PT 4 slot times_ 01: The threshold is Pause time minus 28 slot times _PT 28 slot times_ 10: The threshold is Pause time minus 144 slot times _PT 144 slot times_ 11: The threshold is Pause time minus 256 slot times _PT 256 slot times_ The slot time is defined as the time taken to transmit 512 bits _64 bytes_ on the GMII or MII interface"]
    #[inline(always)]
    pub fn plt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 7 - Disable ZeroQuanta Pause When this bit is set, it disables the automatic generation of the ZeroQuanta Pause frames on the deassertion of the flowcontrol signal from the FIFO layer _MTL or external sideband flow control signal sbd_flowctrl_i/mti_flowctrl_i_ When this bit is reset, normal operation with automatic ZeroQuanta Pause frame generation is enabled"]
    #[inline(always)]
    pub fn dzpq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 16:31 - Pause Time This field holds the value to be used in the Pause Time field in the transmit control frame If the Pause Time bits is configured to be doublesynchronized to the _G_MII clock domain, then consecutive writes to this register should be performed only after at least four clock cycles in the destination clock domain"]
    #[inline(always)]
    pub fn pt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Flow Control Busy or Backpressure Activate This bit initiates a Pause frame in the fullduplex mode and activates the backpressure function in the halfduplex mode if the TFE bit is set In the fullduplex mode, this bit should be read as 1'b0 before writing to the Flow Control register To initiate a Pause frame, the Application must set this bit to 1'b1 During a transfer of the Control Frame, this bit continues to be set to signify that a frame transmission is in progress After the completion of Pause frame transmission, the MAC resets this bit to 1'b0 The Flow Control register should not be written to until this bit is cleared In the halfduplex mode, when this bit is set _and TFE is set_, then backpressure is asserted by the MAC During backpressure, when the MAC receives a new frame, the transmitter starts sending a JAM pattern resulting in a collision This control register bit is logically ORed with the mti_flowctrl_i input signal for the backpressure function When the MAC is configured for the fullduplex mode, the BPA is automatically disabled"]
    #[inline(always)]
    pub fn fcb_bpa(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Transmit Flow Control Enable In the fullduplex mode, when this bit is set, the MAC enables the flow control operation to transmit Pause frames When this bit is reset, the flow control operation in the MAC is disabled, and the MAC does not transmit any Pause frames In the halfduplex mode, when this bit is set, the MAC enables the backpressure operation When this bit is reset, the backpressure feature is disabled"]
    #[inline(always)]
    pub fn tfe(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Receive Flow Control Enable When this bit is set, the MAC decodes the received Pause frame and disables its transmitter for a specified _Pause_ time When this bit is reset, the decode function of the Pause frame is disabled"]
    #[inline(always)]
    pub fn receive_flow_ctrl_e(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Unicast Pause Frame Detect A pause frame is processed when it has the unique multicast address specified in the IEEE Std 8023 When this bit is set, the MAC can also detect Pause frames with unicast address of the station This unicast address should be as specified in the MAC Address0 High Register and MAC Address0 Low Register When this bit is reset, the MAC only detects Pause frames with unique multicast address Note: The MAC does not process a Pause frame if the multicast address of received frame is different from the unique multicast address"]
    #[inline(always)]
    pub fn up(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - Pause Low Threshold This field configures the threshold of the Pause timer at which the input flow control signal mti_flowctrl_i _or sbd_flowctrl_i_ is checked for automatic retransmission of the Pause frame The threshold values should be always less than the Pause Time configured in Bits\\[31:16\\] For example, if PT = 100H _256 slottimes_, and PLT = 01, then a second Pause frame is automatically transmitted if the mti_flowctrl_i signal is asserted at 228 _256 28_ slot times after the first Pause frame is transmitted The following list provides the threshold values for different values: 00: The threshold is Pause time minus 4 slot times _PT 4 slot times_ 01: The threshold is Pause time minus 28 slot times _PT 28 slot times_ 10: The threshold is Pause time minus 144 slot times _PT 144 slot times_ 11: The threshold is Pause time minus 256 slot times _PT 256 slot times_ The slot time is defined as the time taken to transmit 512 bits _64 bytes_ on the GMII or MII interface"]
    #[inline(always)]
    pub fn plt(&mut self) -> crate::FieldWriter<'_, FC_SPEC, 2> {
        <crate::FieldWriter<'_, FC_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 7 - Disable ZeroQuanta Pause When this bit is set, it disables the automatic generation of the ZeroQuanta Pause frames on the deassertion of the flowcontrol signal from the FIFO layer _MTL or external sideband flow control signal sbd_flowctrl_i/mti_flowctrl_i_ When this bit is reset, normal operation with automatic ZeroQuanta Pause frame generation is enabled"]
    #[inline(always)]
    pub fn dzpq(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 16:31 - Pause Time This field holds the value to be used in the Pause Time field in the transmit control frame If the Pause Time bits is configured to be doublesynchronized to the _G_MII clock domain, then consecutive writes to this register should be performed only after at least four clock cycles in the destination clock domain"]
    #[inline(always)]
    pub fn pt(&mut self) -> crate::FieldWriter<'_, FC_SPEC, 16, u16> {
        <crate::FieldWriter<'_, FC_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`FC` register"]
pub struct FC_SPEC;
unsafe impl crate::RegisterSpec for FC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
