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
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Promiscuous Mode When this bit is set, the Address Filter module passes all incoming frames irrespective of the destination or source address The SA or DA Filter Fails status bits of the Receive Status Word are always cleared when PR is set"]
    #[inline(always)]
    pub fn pmode(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Hash Unicast When set, the MAC performs destination address filtering of unicast frames according to the hash table When reset, the MAC performs a perfect destination address filtering for unicast frames, that is, it compares the DA field with the values programmed in DA registers If Hash Filter is not selected during core configuration, this bit is reserved _and RO_"]
    #[inline(always)]
    pub fn huc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Hash Multicast When set, the MAC performs destination address filtering of received multicast frames according to the hash table When reset, the MAC performs a perfect destination address filtering for multicast frames, that is, it compares the DA field with the values programmed in DA registers If Hash Filter is not selected during core configuration, this bit is reserved _and RO_"]
    #[inline(always)]
    pub fn hmc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - DA Inverse Filtering When this bit is set, the Address Check block operates in inverse filtering mode for the DA address comparison for both unicast and multicast frames When reset, normal filtering of frames is performed"]
    #[inline(always)]
    pub fn daif(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Pass All Multicast When set, this bit indicates that all received frames with a multicast destination address _first bit in the destination address field is '1'_ are passed When reset, filtering of multicast frame depends on HMC bit"]
    #[inline(always)]
    pub fn pam(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Disable Broadcast Frames When this bit is set, the AFM module blocks all incoming broadcast frames In addition, it overrides all other filter settings When this bit is reset, the AFM module passes all received broadcast frames"]
    #[inline(always)]
    pub fn dbf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - Pass Control Frames These bits control the forwarding of all control frames _including unicast and multicast Pause frames_ 00: MAC filters all control frames from reaching the application 01: MAC forwards all control frames except Pause frames to application even if they fail the Address filter 10: MAC forwards all control frames to application even if they fail the Address Filter 11: MAC forwards control frames that pass the Address Filter The following conditions should be true for the Pause frames processing: Condition 1 : The MAC is in the fullduplex mode and flow control is enabled by setting Bit 2 _RFE_ of Register 6 _Flow Control Register_ to 1 Condition 2 : The destination address _DA_ of the received frame matches the special multicast address or the MAC Address 0 when Bit 3 _UP_ of the Register 6 _Flow Control Register_ is set Condition 3: The Type field of the received frame is 0x8808 and the OPCODE field is 0x0001 Note: This field should be set to 01 only when the Condition 1 is true, that is, the MAC is programmed to operate in the fullduplex mode and the RFE bit is enabled Otherwise, the Pause frame filtering may be inconsistent When Condition 1 is false, the Pause frames are considered as generic control frames Therefore, to pass all control frames _including Pause frames_ when the fullduplex mode and flow control is not enabled, you should set the PCF field to 10 or 11 _as required by the application_"]
    #[inline(always)]
    pub fn pcf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 8 - SA Inverse Filtering When this bit is set, the Address Check block operates in inverse filtering mode for the SA address comparison The frames whose SA matches the SA registers are marked as failing the SA Address filter When this bit is reset, frames whose SA does not match the SA registers are marked as failing the SA Address filter"]
    #[inline(always)]
    pub fn saif(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Source Address Filter Enable When this bit is set, the MAC compares the SA field of the received frames with the values programmed in the enabled SA registers If the comparison fails, the MAC drops the frame When this bit is reset, the MAC forwards the received frame to the application with updated SAF bit of the Rx Status depending on the SA address comparison Note: According to the IEEE specification, Bit 47 of the SA is reserved and set to 0 However, in DWC_gmac, the MAC compares all 48 bits The software driver should take this into consideration while programming the MAC address registers for SA"]
    #[inline(always)]
    pub fn safe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Hash or Perfect Filter When this bit is set, it configures the address filter to pass a frame if it matches either the perfect filtering or the hash filtering as set by the HMC or HUC bits When this bit is low and the HUC or HMC bit is set, the frame is passed only if it matches the Hash filter This bit is reserved _and RO_ if the Hash filter is not selected during core configuration"]
    #[inline(always)]
    pub fn hpf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 16 - VLAN Tag Filter Enable When set, this bit enables the MAC to drop VLAN tagged frames that do not match the VLAN Tag comparison When reset, the MAC forwards all frames irrespective of the match status of the VLAN Tag"]
    #[inline(always)]
    pub fn vtfe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 20 - Layer 3 and Layer 4 Filter Enable When set, this bit enables the MAC to drop frames that do not match the enabled Layer 3 and Layer 4 filters If Layer 3 or Layer 4 filters are not enabled for matching, this bit does not have any effect When reset, the MAC forwards all frames irrespective of the match status of the Layer 3 and Layer 4 fields If the Layer 3 and Layer 4 Filtering feature is not selected during core configuration, this bit is reserved _RO with default value_"]
    #[inline(always)]
    pub fn ipfe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Drop nonTCP/UDP over IP Frames When set, this bit enables the MAC to drop the nonTCP or UDP over IP frames The MAC forward only those frames that are processed by the Layer 4 filter When reset, this bit enables the MAC to forward all nonTCP or UDP over IP frames If the Layer 3 and Layer 4 Filtering feature is not selected during core configuration, this bit is reserved _RO with default value_"]
    #[inline(always)]
    pub fn dntu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 31 - Receive All When this bit is set, the MAC Receiver module passes all received frames, irrespective of whether they pass the address filter or not, to the Application The result of the SA or DA filtering is updated _pass or fail_ in the corresponding bits in the Receive Status Word When this bit is reset, the Receiver module passes only those frames to the Application that pass the SA or DA address filter"]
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
    #[doc = "Bit 0 - Promiscuous Mode When this bit is set, the Address Filter module passes all incoming frames irrespective of the destination or source address The SA or DA Filter Fails status bits of the Receive Status Word are always cleared when PR is set"]
    #[inline(always)]
    pub fn pmode(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Hash Unicast When set, the MAC performs destination address filtering of unicast frames according to the hash table When reset, the MAC performs a perfect destination address filtering for unicast frames, that is, it compares the DA field with the values programmed in DA registers If Hash Filter is not selected during core configuration, this bit is reserved _and RO_"]
    #[inline(always)]
    pub fn huc(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Hash Multicast When set, the MAC performs destination address filtering of received multicast frames according to the hash table When reset, the MAC performs a perfect destination address filtering for multicast frames, that is, it compares the DA field with the values programmed in DA registers If Hash Filter is not selected during core configuration, this bit is reserved _and RO_"]
    #[inline(always)]
    pub fn hmc(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - DA Inverse Filtering When this bit is set, the Address Check block operates in inverse filtering mode for the DA address comparison for both unicast and multicast frames When reset, normal filtering of frames is performed"]
    #[inline(always)]
    pub fn daif(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Pass All Multicast When set, this bit indicates that all received frames with a multicast destination address _first bit in the destination address field is '1'_ are passed When reset, filtering of multicast frame depends on HMC bit"]
    #[inline(always)]
    pub fn pam(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Disable Broadcast Frames When this bit is set, the AFM module blocks all incoming broadcast frames In addition, it overrides all other filter settings When this bit is reset, the AFM module passes all received broadcast frames"]
    #[inline(always)]
    pub fn dbf(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:7 - Pass Control Frames These bits control the forwarding of all control frames _including unicast and multicast Pause frames_ 00: MAC filters all control frames from reaching the application 01: MAC forwards all control frames except Pause frames to application even if they fail the Address filter 10: MAC forwards all control frames to application even if they fail the Address Filter 11: MAC forwards control frames that pass the Address Filter The following conditions should be true for the Pause frames processing: Condition 1 : The MAC is in the fullduplex mode and flow control is enabled by setting Bit 2 _RFE_ of Register 6 _Flow Control Register_ to 1 Condition 2 : The destination address _DA_ of the received frame matches the special multicast address or the MAC Address 0 when Bit 3 _UP_ of the Register 6 _Flow Control Register_ is set Condition 3: The Type field of the received frame is 0x8808 and the OPCODE field is 0x0001 Note: This field should be set to 01 only when the Condition 1 is true, that is, the MAC is programmed to operate in the fullduplex mode and the RFE bit is enabled Otherwise, the Pause frame filtering may be inconsistent When Condition 1 is false, the Pause frames are considered as generic control frames Therefore, to pass all control frames _including Pause frames_ when the fullduplex mode and flow control is not enabled, you should set the PCF field to 10 or 11 _as required by the application_"]
    #[inline(always)]
    pub fn pcf(&mut self) -> crate::FieldWriter<'_, FF_SPEC, 2> {
        <crate::FieldWriter<'_, FF_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bit 8 - SA Inverse Filtering When this bit is set, the Address Check block operates in inverse filtering mode for the SA address comparison The frames whose SA matches the SA registers are marked as failing the SA Address filter When this bit is reset, frames whose SA does not match the SA registers are marked as failing the SA Address filter"]
    #[inline(always)]
    pub fn saif(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Source Address Filter Enable When this bit is set, the MAC compares the SA field of the received frames with the values programmed in the enabled SA registers If the comparison fails, the MAC drops the frame When this bit is reset, the MAC forwards the received frame to the application with updated SAF bit of the Rx Status depending on the SA address comparison Note: According to the IEEE specification, Bit 47 of the SA is reserved and set to 0 However, in DWC_gmac, the MAC compares all 48 bits The software driver should take this into consideration while programming the MAC address registers for SA"]
    #[inline(always)]
    pub fn safe(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Hash or Perfect Filter When this bit is set, it configures the address filter to pass a frame if it matches either the perfect filtering or the hash filtering as set by the HMC or HUC bits When this bit is low and the HUC or HMC bit is set, the frame is passed only if it matches the Hash filter This bit is reserved _and RO_ if the Hash filter is not selected during core configuration"]
    #[inline(always)]
    pub fn hpf(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 16 - VLAN Tag Filter Enable When set, this bit enables the MAC to drop VLAN tagged frames that do not match the VLAN Tag comparison When reset, the MAC forwards all frames irrespective of the match status of the VLAN Tag"]
    #[inline(always)]
    pub fn vtfe(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 20 - Layer 3 and Layer 4 Filter Enable When set, this bit enables the MAC to drop frames that do not match the enabled Layer 3 and Layer 4 filters If Layer 3 or Layer 4 filters are not enabled for matching, this bit does not have any effect When reset, the MAC forwards all frames irrespective of the match status of the Layer 3 and Layer 4 fields If the Layer 3 and Layer 4 Filtering feature is not selected during core configuration, this bit is reserved _RO with default value_"]
    #[inline(always)]
    pub fn ipfe(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Drop nonTCP/UDP over IP Frames When set, this bit enables the MAC to drop the nonTCP or UDP over IP frames The MAC forward only those frames that are processed by the Layer 4 filter When reset, this bit enables the MAC to forward all nonTCP or UDP over IP frames If the Layer 3 and Layer 4 Filtering feature is not selected during core configuration, this bit is reserved _RO with default value_"]
    #[inline(always)]
    pub fn dntu(&mut self) -> crate::BitWriter<'_, FF_SPEC> {
        <crate::BitWriter<'_, FF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 31 - Receive All When this bit is set, the MAC Receiver module passes all received frames, irrespective of whether they pass the address filter or not, to the Application The result of the SA or DA filtering is updated _pass or fail_ in the corresponding bits in the Receive Status Word When this bit is reset, the Receiver module passes only those frames to the Application that pass the SA or DA address filter"]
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
