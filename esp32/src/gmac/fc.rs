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
#[doc = "This field configures the threshold of the Pause timer automatic retransmission of the Pause frame.The threshold values should be always less than the Pause Time configured in Bits\\[31:16\\]. For example if PT = 100H (256 slot-times) and PLT = 01 then a second Pause frame is automatically transmitted at 228 (256-28) slot times after the first Pause frame is transmitted. The following list provides the threshold values for different values: 2'b00: The threshold is Pause time minus 4 slot times (PT-4 slot times). 2'b01: The threshold is Pause time minus 28 slot times (PT-28 slot times). 2'b10: The threshold is Pause time minus 144 slot times (PT-144 slot times). 2'b11: The threshold is Pause time minus 256 slot times (PT-256 slot times). The slot time is defined as the time taken to transmit 512 bits (64 bytes) on the MII interface.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PLT {
    #[doc = "0: Pause time minus 4 slot times."]
    Minus4   = 0,
    #[doc = "1: Pause time minus 28 slot times."]
    Minus28  = 1,
    #[doc = "2: Pause time minus 144 slot times."]
    Minus144 = 2,
    #[doc = "3: Pause time minus 256 slot times."]
    Minus256 = 3,
}
impl From<PLT> for u8 {
    #[inline(always)]
    fn from(variant: PLT) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PLT {
    type Ux = u8;
}
impl crate::IsEnum for PLT {}
impl crate::FieldReader<PLT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PLT {
        match self.bits {
            0 => PLT::Minus4,
            1 => PLT::Minus28,
            2 => PLT::Minus144,
            3 => PLT::Minus256,
            _ => unreachable!(),
        }
    }
    #[doc = "Pause time minus 4 slot times."]
    #[inline(always)]
    pub fn is_minus4(&self) -> bool {
        *self == PLT::Minus4
    }
    #[doc = "Pause time minus 28 slot times."]
    #[inline(always)]
    pub fn is_minus28(&self) -> bool {
        *self == PLT::Minus28
    }
    #[doc = "Pause time minus 144 slot times."]
    #[inline(always)]
    pub fn is_minus144(&self) -> bool {
        *self == PLT::Minus144
    }
    #[doc = "Pause time minus 256 slot times."]
    #[inline(always)]
    pub fn is_minus256(&self) -> bool {
        *self == PLT::Minus256
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, PLT, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Pause time minus 4 slot times."]
    #[inline(always)]
    pub fn minus4(self) -> &'a mut REG::W {
        self.variant(PLT::Minus4)
    }
    #[doc = "Pause time minus 28 slot times."]
    #[inline(always)]
    pub fn minus28(self) -> &'a mut REG::W {
        self.variant(PLT::Minus28)
    }
    #[doc = "Pause time minus 144 slot times."]
    #[inline(always)]
    pub fn minus144(self) -> &'a mut REG::W {
        self.variant(PLT::Minus144)
    }
    #[doc = "Pause time minus 256 slot times."]
    #[inline(always)]
    pub fn minus256(self) -> &'a mut REG::W {
        self.variant(PLT::Minus256)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - This bit initiates a Pause frame in the full-duplex mode and activates the backpressure function in the half-duplex mode if the TFCE bit is set. In the full-duplex mode this bit should be read as 1'b0 before writing to the Flow Control register. To initiate a Pause frame the Application must set this bit to 1'b1. During a transfer of the Control Frame this bit continues to be set to signify that a frame transmission is in progress. After the completion of Pause frame transmission the MAC resets this bit to 1'b0. The Flow Control register should not be written to until this bit is cleared. In the half-duplex mode when this bit is set (and TFCE is set) then backpressure is asserted by the MAC. During backpressure when the MAC receives a new frame the transmitter starts sending a JAM pattern resulting in a collision. When the MAC is configured for the full-duplex mode the BPA(backpressure activate) is automatically disabled."]
    #[inline(always)]
    pub fn fcbba(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - In the full-duplex mode when this bit is set the MAC enables the flow control operation to transmit Pause frames. When this bit is reset the flow control operation in the MAC is disabled and the MAC does not transmit any Pause frames. In the half-duplex mode when this bit is set the MAC enables the backpressure operation. When this bit is reset the backpressure feature is Disabled."]
    #[inline(always)]
    pub fn tfce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - When this bit is set the MAC decodes the received Pause frame and disables its transmitter for a specified (Pause) time. When this bit is reset the decode function of the Pause frame is disabled."]
    #[inline(always)]
    pub fn rfce(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - A pause frame is processed when it has the unique multicast address specified in the IEEE Std 802.3. When this bit is set the MAC can also detect Pause frames with unicast address of the station. This unicast address should be as specified in the EMACADDR0 High Register and EMACADDR0 Low Register. When this bit is reset the MAC only detects Pause frames with unique multicast address."]
    #[inline(always)]
    pub fn upfd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - This field configures the threshold of the Pause timer automatic retransmission of the Pause frame.The threshold values should be always less than the Pause Time configured in Bits\\[31:16\\]. For example if PT = 100H (256 slot-times) and PLT = 01 then a second Pause frame is automatically transmitted at 228 (256-28) slot times after the first Pause frame is transmitted. The following list provides the threshold values for different values: 2'b00: The threshold is Pause time minus 4 slot times (PT-4 slot times). 2'b01: The threshold is Pause time minus 28 slot times (PT-28 slot times). 2'b10: The threshold is Pause time minus 144 slot times (PT-144 slot times). 2'b11: The threshold is Pause time minus 256 slot times (PT-256 slot times). The slot time is defined as the time taken to transmit 512 bits (64 bytes) on the MII interface."]
    #[inline(always)]
    pub fn plt(&self) -> crate::FieldReader<PLT> {
        <crate::FieldReader<PLT>>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 7 - When this bit is set it disables the automatic generation of the Zero-Quanta Pause frames on the de-assertion of the flow-control signal from the FIFO layer. When this bit is reset normal operation with automatic Zero-Quanta Pause frame generation is enabled."]
    #[inline(always)]
    pub fn dzpq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 16:31 - This field holds the value to be used in the Pause Time field in the transmit control frame. If the Pause Time bits is configured to be double-synchronized to the MII clock domain then consecutive writes to this register should be performed only after at least four clock cycles in the destination clock domain."]
    #[inline(always)]
    pub fn pause_time(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bit 0 - This bit initiates a Pause frame in the full-duplex mode and activates the backpressure function in the half-duplex mode if the TFCE bit is set. In the full-duplex mode this bit should be read as 1'b0 before writing to the Flow Control register. To initiate a Pause frame the Application must set this bit to 1'b1. During a transfer of the Control Frame this bit continues to be set to signify that a frame transmission is in progress. After the completion of Pause frame transmission the MAC resets this bit to 1'b0. The Flow Control register should not be written to until this bit is cleared. In the half-duplex mode when this bit is set (and TFCE is set) then backpressure is asserted by the MAC. During backpressure when the MAC receives a new frame the transmitter starts sending a JAM pattern resulting in a collision. When the MAC is configured for the full-duplex mode the BPA(backpressure activate) is automatically disabled."]
    #[inline(always)]
    pub fn fcbba(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - In the full-duplex mode when this bit is set the MAC enables the flow control operation to transmit Pause frames. When this bit is reset the flow control operation in the MAC is disabled and the MAC does not transmit any Pause frames. In the half-duplex mode when this bit is set the MAC enables the backpressure operation. When this bit is reset the backpressure feature is Disabled."]
    #[inline(always)]
    pub fn tfce(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - When this bit is set the MAC decodes the received Pause frame and disables its transmitter for a specified (Pause) time. When this bit is reset the decode function of the Pause frame is disabled."]
    #[inline(always)]
    pub fn rfce(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - A pause frame is processed when it has the unique multicast address specified in the IEEE Std 802.3. When this bit is set the MAC can also detect Pause frames with unicast address of the station. This unicast address should be as specified in the EMACADDR0 High Register and EMACADDR0 Low Register. When this bit is reset the MAC only detects Pause frames with unique multicast address."]
    #[inline(always)]
    pub fn upfd(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - This field configures the threshold of the Pause timer automatic retransmission of the Pause frame.The threshold values should be always less than the Pause Time configured in Bits\\[31:16\\]. For example if PT = 100H (256 slot-times) and PLT = 01 then a second Pause frame is automatically transmitted at 228 (256-28) slot times after the first Pause frame is transmitted. The following list provides the threshold values for different values: 2'b00: The threshold is Pause time minus 4 slot times (PT-4 slot times). 2'b01: The threshold is Pause time minus 28 slot times (PT-28 slot times). 2'b10: The threshold is Pause time minus 144 slot times (PT-144 slot times). 2'b11: The threshold is Pause time minus 256 slot times (PT-256 slot times). The slot time is defined as the time taken to transmit 512 bits (64 bytes) on the MII interface."]
    #[inline(always)]
    pub fn plt(&mut self) -> crate::FieldWriter<'_, FC_SPEC, 2, PLT, crate::Safe> {
        <crate::FieldWriter<'_, FC_SPEC, 2, PLT, crate::Safe>>::new(self, 4)
    }
    #[doc = "Bit 7 - When this bit is set it disables the automatic generation of the Zero-Quanta Pause frames on the de-assertion of the flow-control signal from the FIFO layer. When this bit is reset normal operation with automatic Zero-Quanta Pause frame generation is enabled."]
    #[inline(always)]
    pub fn dzpq(&mut self) -> crate::BitWriter<'_, FC_SPEC> {
        <crate::BitWriter<'_, FC_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 16:31 - This field holds the value to be used in the Pause Time field in the transmit control frame. If the Pause Time bits is configured to be double-synchronized to the MII clock domain then consecutive writes to this register should be performed only after at least four clock cycles in the destination clock domain."]
    #[inline(always)]
    pub fn pause_time(&mut self) -> crate::FieldWriter<'_, FC_SPEC, 16, u16> {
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
