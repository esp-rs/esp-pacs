#[doc = "Register `HCCHAR10` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HCCHAR10` writer"]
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
    #[doc = "Bits 0:10 - Maximum Packet Size (MPS) Indicates the maximum packet size of the associated endpoint."]
    #[inline(always)]
    pub fn mps(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:14 - Endpoint Number (EPNum) Indicates the endpoint number on the device serving as the data source or sink."]
    #[inline(always)]
    pub fn epnum(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x0f) as u8)
    }
    #[doc = "Bit 15 - Endpoint Direction (EPDir) Indicates whether the transaction is IN or OUT. - 1'b0: OUT - 1'b1: IN"]
    #[inline(always)]
    pub fn epdir(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17 - Low-Speed Device (LSpdDev) This field is Set by the application to indicate that this channel is communicating to a low-speed device. The application must program this bit when a low speed device is connected to the host through an FS HUB. The DWC_otg Host core uses this field to drive the XCVR_SELECT signal to 2'b11 while communicating to the LS Device through the FS hub. Note: In a peer to peer setup, the DWC_otg Host core ignores this bit even if it is set by the application software."]
    #[inline(always)]
    pub fn lspddev(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19 - Endpoint Type (EPType) Indicates the transfer type selected. - 2'b00: Control - 2'b01: Isochronous - 2'b10: Bulk - 2'b11: Interrupt"]
    #[inline(always)]
    pub fn eptype(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:21 - Multi Count (MC) / Error Count (EC) When the Split Enable bit of the Host Channel-n Split Control register (HCSPLTn.SpltEna) is reset (1'b0), this field indicates to the host the number of transactions that must be executed per microframe for this periodic endpoint. For non periodic transfers, this field is used only in DMA mode, and specifies the number packets to be fetched for this channel before the internal DMA engine changes arbitration. - 2'b00: Reserved This field yields undefined results. - 2'b01: 1 transaction - 2'b10: 2 transactions to be issued for this endpoint per microframe - 2'b11: 3 transactions to be issued for this endpoint per microframe When HCSPLTn.SpltEna is Set (1'b1), this field indicates the number of immediate retries to be performed for a periodic split transactions on transaction errors. This field must be Set to at least 2'b01."]
    #[inline(always)]
    pub fn ec(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 3) as u8)
    }
    #[doc = "Bits 22:28 - Device Address (DevAddr) This field selects the specific device serving as the data source or sink."]
    #[inline(always)]
    pub fn devaddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x7f) as u8)
    }
    #[doc = "Bit 29 - Odd Frame (OddFrm) This field is set (reset) by the application to indicate that the OTG host must perform a transfer in an odd (micro)Frame. This field is applicable for only periodic (isochronous and interrupt) transactions. - 1'b0: Even (micro)Frame - 1'b1: Odd (micro)Frame"]
    #[inline(always)]
    pub fn oddfrm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Channel Disable (ChDis) The application sets this bit to stop transmitting/receiving data on a channel, even before the transfer for that channel is complete. The application must wait for the Channel Disabled interrupt before treating the channel as disabled."]
    #[inline(always)]
    pub fn chdis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Channel Enable (ChEna) When Scatter/Gather mode is enabled - 1'b0: Indicates that the descriptor structure is not yet ready. - 1'b1: Indicates that the descriptor structure and data buffer with data is setup and this channel can access the descriptor. When Scatter/Gather mode is disabled This field is set by the application and cleared by the OTG host. - 1'b0: Channel disabled - 1'b1: Channel enabled"]
    #[inline(always)]
    pub fn chena(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:10 - Maximum Packet Size (MPS) Indicates the maximum packet size of the associated endpoint."]
    #[inline(always)]
    pub fn mps(&mut self) -> crate::FieldWriter<'_, HCCHAR10_SPEC, 11, u16> {
        <crate::FieldWriter<'_, HCCHAR10_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:14 - Endpoint Number (EPNum) Indicates the endpoint number on the device serving as the data source or sink."]
    #[inline(always)]
    pub fn epnum(&mut self) -> crate::FieldWriter<'_, HCCHAR10_SPEC, 4> {
        <crate::FieldWriter<'_, HCCHAR10_SPEC, 4>>::new(self, 11)
    }
    #[doc = "Bit 15 - Endpoint Direction (EPDir) Indicates whether the transaction is IN or OUT. - 1'b0: OUT - 1'b1: IN"]
    #[inline(always)]
    pub fn epdir(&mut self) -> crate::BitWriter<'_, HCCHAR10_SPEC> {
        <crate::BitWriter<'_, HCCHAR10_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 17 - Low-Speed Device (LSpdDev) This field is Set by the application to indicate that this channel is communicating to a low-speed device. The application must program this bit when a low speed device is connected to the host through an FS HUB. The DWC_otg Host core uses this field to drive the XCVR_SELECT signal to 2'b11 while communicating to the LS Device through the FS hub. Note: In a peer to peer setup, the DWC_otg Host core ignores this bit even if it is set by the application software."]
    #[inline(always)]
    pub fn lspddev(&mut self) -> crate::BitWriter<'_, HCCHAR10_SPEC> {
        <crate::BitWriter<'_, HCCHAR10_SPEC>>::new(self, 17)
    }
    #[doc = "Bits 18:19 - Endpoint Type (EPType) Indicates the transfer type selected. - 2'b00: Control - 2'b01: Isochronous - 2'b10: Bulk - 2'b11: Interrupt"]
    #[inline(always)]
    pub fn eptype(&mut self) -> crate::FieldWriter<'_, HCCHAR10_SPEC, 2> {
        <crate::FieldWriter<'_, HCCHAR10_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 20:21 - Multi Count (MC) / Error Count (EC) When the Split Enable bit of the Host Channel-n Split Control register (HCSPLTn.SpltEna) is reset (1'b0), this field indicates to the host the number of transactions that must be executed per microframe for this periodic endpoint. For non periodic transfers, this field is used only in DMA mode, and specifies the number packets to be fetched for this channel before the internal DMA engine changes arbitration. - 2'b00: Reserved This field yields undefined results. - 2'b01: 1 transaction - 2'b10: 2 transactions to be issued for this endpoint per microframe - 2'b11: 3 transactions to be issued for this endpoint per microframe When HCSPLTn.SpltEna is Set (1'b1), this field indicates the number of immediate retries to be performed for a periodic split transactions on transaction errors. This field must be Set to at least 2'b01."]
    #[inline(always)]
    pub fn ec(&mut self) -> crate::FieldWriter<'_, HCCHAR10_SPEC, 2> {
        <crate::FieldWriter<'_, HCCHAR10_SPEC, 2>>::new(self, 20)
    }
    #[doc = "Bits 22:28 - Device Address (DevAddr) This field selects the specific device serving as the data source or sink."]
    #[inline(always)]
    pub fn devaddr(&mut self) -> crate::FieldWriter<'_, HCCHAR10_SPEC, 7> {
        <crate::FieldWriter<'_, HCCHAR10_SPEC, 7>>::new(self, 22)
    }
    #[doc = "Bit 29 - Odd Frame (OddFrm) This field is set (reset) by the application to indicate that the OTG host must perform a transfer in an odd (micro)Frame. This field is applicable for only periodic (isochronous and interrupt) transactions. - 1'b0: Even (micro)Frame - 1'b1: Odd (micro)Frame"]
    #[inline(always)]
    pub fn oddfrm(&mut self) -> crate::BitWriter<'_, HCCHAR10_SPEC> {
        <crate::BitWriter<'_, HCCHAR10_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Channel Disable (ChDis) The application sets this bit to stop transmitting/receiving data on a channel, even before the transfer for that channel is complete. The application must wait for the Channel Disabled interrupt before treating the channel as disabled."]
    #[inline(always)]
    pub fn chdis(&mut self) -> crate::BitWriter<'_, HCCHAR10_SPEC> {
        <crate::BitWriter<'_, HCCHAR10_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Channel Enable (ChEna) When Scatter/Gather mode is enabled - 1'b0: Indicates that the descriptor structure is not yet ready. - 1'b1: Indicates that the descriptor structure and data buffer with data is setup and this channel can access the descriptor. When Scatter/Gather mode is disabled This field is set by the application and cleared by the OTG host. - 1'b0: Channel disabled - 1'b1: Channel enabled"]
    #[inline(always)]
    pub fn chena(&mut self) -> crate::BitWriter<'_, HCCHAR10_SPEC> {
        <crate::BitWriter<'_, HCCHAR10_SPEC>>::new(self, 31)
    }
}
#[doc = "`HCCHAR10` register"]
pub struct HCCHAR10_SPEC;
unsafe impl crate::RegisterSpec for HCCHAR10_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
