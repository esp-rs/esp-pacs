#[doc = "Register `FF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "These bits control the forwarding of all control frames (including unicast and multicast Pause frames). 2'b00: MAC filters all control frames from reaching the application. 2'b01: MAC forwards all control frames except Pause frames to application even if they fail the Address filter. 2'b10: MAC forwards all control frames to application even if they fail the Address Filter. 2'b11: MAC forwards control frames that pass the Address Filter.The following conditions should be true for the Pause frames processing: Condition 1: The MAC is in the full-duplex mode and flow control is enabled by setting Bit 2 (RFE) of Register (Flow Control Register) to 1. Condition 2: The destination address (DA) of the received frame matches the special multicast address or the MAC Address 0 when Bit 3 (UP) of the Register(Flow Control Register) is set. Condition 3: The Type field of the received frame is 0x8808 and the OPCODE field is 0x0001.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PCF {
    #[doc = "0: Block all control frames."]
    BlockAll              = 0,
    #[doc = "1: Forward all control frames except pause control frames."]
    ForwardAllExceptPause = 1,
    #[doc = "2: Forward all control frames regardless of address filter."]
    ForwardAll            = 2,
    #[doc = "3: Forward control frames that pass the address filter."]
    ForwardFiltered       = 3,
}
impl From<PCF> for u8 {
    #[inline(always)]
    fn from(variant: PCF) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PCF {
    type Ux = u8;
}
impl crate::IsEnum for PCF {}
impl crate::FieldReader<PCF> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PCF {
        match self.bits {
            0 => PCF::BlockAll,
            1 => PCF::ForwardAllExceptPause,
            2 => PCF::ForwardAll,
            3 => PCF::ForwardFiltered,
            _ => unreachable!(),
        }
    }
    #[doc = "Block all control frames."]
    #[inline(always)]
    pub fn is_block_all(&self) -> bool {
        *self == PCF::BlockAll
    }
    #[doc = "Forward all control frames except pause control frames."]
    #[inline(always)]
    pub fn is_forward_all_except_pause(&self) -> bool {
        *self == PCF::ForwardAllExceptPause
    }
    #[doc = "Forward all control frames regardless of address filter."]
    #[inline(always)]
    pub fn is_forward_all(&self) -> bool {
        *self == PCF::ForwardAll
    }
    #[doc = "Forward control frames that pass the address filter."]
    #[inline(always)]
    pub fn is_forward_filtered(&self) -> bool {
        *self == PCF::ForwardFiltered
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, PCF, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Block all control frames."]
    #[inline(always)]
    pub fn block_all(self) -> &'a mut REG::W {
        self.variant(PCF::BlockAll)
    }
    #[doc = "Forward all control frames except pause control frames."]
    #[inline(always)]
    pub fn forward_all_except_pause(self) -> &'a mut REG::W {
        self.variant(PCF::ForwardAllExceptPause)
    }
    #[doc = "Forward all control frames regardless of address filter."]
    #[inline(always)]
    pub fn forward_all(self) -> &'a mut REG::W {
        self.variant(PCF::ForwardAll)
    }
    #[doc = "Forward control frames that pass the address filter."]
    #[inline(always)]
    pub fn forward_filtered(self) -> &'a mut REG::W {
        self.variant(PCF::ForwardFiltered)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - When this bit is set the Address Filter module passes all incoming frames irrespective of the destination or source address. The SA or DA Filter Fails status bits of the Receive Status Word are always cleared when PR(PRI_RATIO) is set."]
    #[inline(always)]
    pub fn pmode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 3 - When this bit is set the Address Check block operates in inverse filtering mode for the DA address comparison for both unicast and multicast frames. When reset normal filtering of frames is performed."]
    #[inline(always)]
    pub fn daif(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - When set this bit indicates that all received frames with a multicast destination address (first bit in the destination address field is '1') are passed."]
    #[inline(always)]
    pub fn pam(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - When this bit is set the AFM(Address Filtering Module) module blocks all incoming broadcast frames. In addition it overrides all other filter settings. When this bit is reset the AFM module passes all received broadcast Frames."]
    #[inline(always)]
    pub fn dbf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - These bits control the forwarding of all control frames (including unicast and multicast Pause frames). 2'b00: MAC filters all control frames from reaching the application. 2'b01: MAC forwards all control frames except Pause frames to application even if they fail the Address filter. 2'b10: MAC forwards all control frames to application even if they fail the Address Filter. 2'b11: MAC forwards control frames that pass the Address Filter.The following conditions should be true for the Pause frames processing: Condition 1: The MAC is in the full-duplex mode and flow control is enabled by setting Bit 2 (RFE) of Register (Flow Control Register) to 1. Condition 2: The destination address (DA) of the received frame matches the special multicast address or the MAC Address 0 when Bit 3 (UP) of the Register(Flow Control Register) is set. Condition 3: The Type field of the received frame is 0x8808 and the OPCODE field is 0x0001."]
    #[inline(always)]
    pub fn pcf(&self) -> crate::FieldReader<PCF> {
        <crate::FieldReader<PCF>>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - When this bit is set the Address Check block operates in inverse filtering mode for the SA address comparison. The frames whose SA matches the SA registers are marked as failing the SA Address filter. When this bit is reset frames whose SA does not match the SA registers are marked as failing the SA Address filter."]
    #[inline(always)]
    pub fn saif(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - When this bit is set the MAC compares the SA field of the received frames with the values programmed in the enabled SA registers. If the comparison fails the MAC drops the frame. When this bit is reset the MAC forwards the received frame to the application with updated SAF bit of the Rx Status depending on the SA address comparison."]
    #[inline(always)]
    pub fn safe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 31 - When this bit is set the MAC Receiver module passes all received frames irrespective of whether they pass the address filter or not to the Application. The result of the SA or DA filtering is updated (pass or fail) in the corresponding bits in the Receive Status Word. When this bit is reset the Receiver module passes only those frames to the Application that pass the SA or DA address Filter."]
    #[inline(always)]
    pub fn receive_all(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - When this bit is set the Address Filter module passes all incoming frames irrespective of the destination or source address. The SA or DA Filter Fails status bits of the Receive Status Word are always cleared when PR(PRI_RATIO) is set."]
    #[inline(always)]
    pub fn pmode(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 3 - When this bit is set the Address Check block operates in inverse filtering mode for the DA address comparison for both unicast and multicast frames. When reset normal filtering of frames is performed."]
    #[inline(always)]
    pub fn daif(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - When set this bit indicates that all received frames with a multicast destination address (first bit in the destination address field is '1') are passed."]
    #[inline(always)]
    pub fn pam(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - When this bit is set the AFM(Address Filtering Module) module blocks all incoming broadcast frames. In addition it overrides all other filter settings. When this bit is reset the AFM module passes all received broadcast Frames."]
    #[inline(always)]
    pub fn dbf(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:7 - These bits control the forwarding of all control frames (including unicast and multicast Pause frames). 2'b00: MAC filters all control frames from reaching the application. 2'b01: MAC forwards all control frames except Pause frames to application even if they fail the Address filter. 2'b10: MAC forwards all control frames to application even if they fail the Address Filter. 2'b11: MAC forwards control frames that pass the Address Filter.The following conditions should be true for the Pause frames processing: Condition 1: The MAC is in the full-duplex mode and flow control is enabled by setting Bit 2 (RFE) of Register (Flow Control Register) to 1. Condition 2: The destination address (DA) of the received frame matches the special multicast address or the MAC Address 0 when Bit 3 (UP) of the Register(Flow Control Register) is set. Condition 3: The Type field of the received frame is 0x8808 and the OPCODE field is 0x0001."]
    #[inline(always)]
    pub fn pcf(&mut self) -> crate::FieldWriter<'_, FF_SPEC, 2, PCF, crate::Safe> {
        <crate::FieldWriter<'_, FF_SPEC, 2, PCF, crate::Safe>>::new(self, 6)
    }
    #[doc = "Bit 8 - When this bit is set the Address Check block operates in inverse filtering mode for the SA address comparison. The frames whose SA matches the SA registers are marked as failing the SA Address filter. When this bit is reset frames whose SA does not match the SA registers are marked as failing the SA Address filter."]
    #[inline(always)]
    pub fn saif(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - When this bit is set the MAC compares the SA field of the received frames with the values programmed in the enabled SA registers. If the comparison fails the MAC drops the frame. When this bit is reset the MAC forwards the received frame to the application with updated SAF bit of the Rx Status depending on the SA address comparison."]
    #[inline(always)]
    pub fn safe(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 31 - When this bit is set the MAC Receiver module passes all received frames irrespective of whether they pass the address filter or not to the Application. The result of the SA or DA filtering is updated (pass or fail) in the corresponding bits in the Receive Status Word. When this bit is reset the Receiver module passes only those frames to the Application that pass the SA or DA address Filter."]
    #[inline(always)]
    pub fn receive_all(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 31)
    }
}
#[doc = "`FF` register"]
pub struct FF_SPEC;
unsafe impl crate::RegisterSpec for FF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
