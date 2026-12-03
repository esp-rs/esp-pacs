#[doc = "Register `DCFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCFG` writer"]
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
    #[doc = "Bits 0:1 - Device Speed (DevSpd) Indicates the speed at which the application requires the core to enumerate, or the maximum speed the application can support. However, the actual bus speed is determined only after the connect sequence is completed, and is based on the speed of the USB host to which the core is connected."]
    #[inline(always)]
    pub fn devspd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Non-Zero-Length Status OUT Handshake (NZStsOUTHShk) The application can use this field to select the handshake the core sends on receiving a nonzero-length data packet during the OUT transaction of a control transfer's Status stage. - 1'b1: Send a STALL handshake on a nonzero-length status OUT transaction and do not send the received OUT packet to the application. - 1'b0: Send the received OUT packet to the application (zerolength or nonzero-length) and send a handshake based on the NAK and STALL bits for the endpoint in the Device Endpoint Control register."]
    #[inline(always)]
    pub fn nzstsouthshk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Enable 32 KHz Suspend mode (Ena32KHzSusp) This bit can be set only if FS PHY interface is selected. Otherwise, this bit needs to be set to zero. If FS PHY interface is chosen and this bit is set, the PHY clock during Suspend must be switched from 48 MHz to 32 KHz."]
    #[inline(always)]
    pub fn ena32khzsusp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:10 - Device Address (DevAddr) The application must program this field after every SetAddress control command."]
    #[inline(always)]
    pub fn devaddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x7f) as u8)
    }
    #[doc = "Bits 11:12 - Periodic Frame Interval (PerFrInt) Indicates the time within a (micro)Frame at which the application must be notified using the End Of Periodic Frame Interrupt. This can be used to determine If all the isochronous traffic for that (micro)Frame is complete. - 2'b00: 80% of the (micro)Frame interval - 2'b01: 85% of the (micro)Frame interval - 2'b10: 90% of the (micro)Frame interval - 2'b11: 95% of the (micro)Frame interval"]
    #[inline(always)]
    pub fn perfrint(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13 - Enable Device OUT NAK (EnDevOutNak) This bit enables setting NAK for Bulk OUT endpoints after the transfer is completed for Device mode Descriptor DMA - 1'b0 : The core does not set NAK after Bulk OUT transfer complete - 1'b1 : The core sets NAK after Bulk OUT transfer complete This bit is one time programmable after reset like any other DCFG register bits."]
    #[inline(always)]
    pub fn endevoutnak(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - XCVRDLY Enables or disables delay between xcvr_sel and txvalid during device chirp"]
    #[inline(always)]
    pub fn xcvrdly(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Erratic Error Interrupt Mask"]
    #[inline(always)]
    pub fn erraticintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17 - Worst-Case Inter-Packet Gap ISOC OUT Support (ipgisocSupt) This bit indicates that the controller supports the worst-case scenario of Rx followed by Rx Inter-Packet Gap (IPG) (32 bit times) as per the UTMI Specification for any token following an ISOC OUT token. Without this support, when any token follows an ISOC OUT token with the worst-case IPG, the controller does not detect the followed token. The worst-case IPG of the controller without this support depends on the AHB and PHY clock frequency."]
    #[inline(always)]
    pub fn ipgisocsupt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 23 - Enable Scatter/gather DMA in device mode (DescDMA). When the Scatter/Gather DMA option selected during configuration of the RTL, the application can Set this bit during initialization to enable the Scatter/Gather DMA operation. Note: This bit must be modified only once after a reset. The following combinations are available for programming: - GAHBCFG.DMAEn=0,DCFG.DescDMA=0 => Slave mode - GAHBCFG.DMAEn=0,DCFG.DescDMA=1 => Invalid - GAHBCFG.DMAEn=1,DCFG.DescDMA=0 => Buffered DMA mode - GAHBCFG.DMAEn=1,DCFG.DescDMA=1 => Scatter/Gather DMA mode"]
    #[inline(always)]
    pub fn descdma(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bits 24:25 - Periodic Scheduling Interval (PerSchIntvl) PerSchIntvl must be programmed for Scatter/Gather DMA mode. This field specifies the amount of time the Internal DMA engine must allocate for fetching periodic IN endpoint data. Based on the number of periodic endpoints, this value must be specified as 25,50 or 75% of (micro)Frame. - When any periodic endpoints are active, the internal DMA engine allocates the specified amount of time in fetching periodic IN endpoint data . - When no periodic endpoints are active, Then the internal DMA engine services non-periodic endpoints, ignoring this field. - After the specified time within a (micro)Frame, the DMA switches to fetching for non-periodic endpoints. -- 2'b00: 25% of (micro)Frame. -- 2'b01: 50% of (micro)Frame. -- 2'b10: 75% of (micro)Frame. -- 2'b11: Reserved. Reset: 2'b00"]
    #[inline(always)]
    pub fn perschintvl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:31 - Resume Validation Period (ResValid) This field is effective only when DCFG.Ena32KHzSusp is set. It controls the resume period when the core resumes from suspend. The core counts for ResValid number of clock cycles to detect a valid resume when this bit is set"]
    #[inline(always)]
    pub fn resvalid(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Device Speed (DevSpd) Indicates the speed at which the application requires the core to enumerate, or the maximum speed the application can support. However, the actual bus speed is determined only after the connect sequence is completed, and is based on the speed of the USB host to which the core is connected."]
    #[inline(always)]
    pub fn devspd(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 2> {
        <crate::FieldWriter<'_, DCFG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Non-Zero-Length Status OUT Handshake (NZStsOUTHShk) The application can use this field to select the handshake the core sends on receiving a nonzero-length data packet during the OUT transaction of a control transfer's Status stage. - 1'b1: Send a STALL handshake on a nonzero-length status OUT transaction and do not send the received OUT packet to the application. - 1'b0: Send the received OUT packet to the application (zerolength or nonzero-length) and send a handshake based on the NAK and STALL bits for the endpoint in the Device Endpoint Control register."]
    #[inline(always)]
    pub fn nzstsouthshk(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Enable 32 KHz Suspend mode (Ena32KHzSusp) This bit can be set only if FS PHY interface is selected. Otherwise, this bit needs to be set to zero. If FS PHY interface is chosen and this bit is set, the PHY clock during Suspend must be switched from 48 MHz to 32 KHz."]
    #[inline(always)]
    pub fn ena32khzsusp(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:10 - Device Address (DevAddr) The application must program this field after every SetAddress control command."]
    #[inline(always)]
    pub fn devaddr(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 7> {
        <crate::FieldWriter<'_, DCFG_SPEC, 7>>::new(self, 4)
    }
    #[doc = "Bits 11:12 - Periodic Frame Interval (PerFrInt) Indicates the time within a (micro)Frame at which the application must be notified using the End Of Periodic Frame Interrupt. This can be used to determine If all the isochronous traffic for that (micro)Frame is complete. - 2'b00: 80% of the (micro)Frame interval - 2'b01: 85% of the (micro)Frame interval - 2'b10: 90% of the (micro)Frame interval - 2'b11: 95% of the (micro)Frame interval"]
    #[inline(always)]
    pub fn perfrint(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 2> {
        <crate::FieldWriter<'_, DCFG_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bit 13 - Enable Device OUT NAK (EnDevOutNak) This bit enables setting NAK for Bulk OUT endpoints after the transfer is completed for Device mode Descriptor DMA - 1'b0 : The core does not set NAK after Bulk OUT transfer complete - 1'b1 : The core sets NAK after Bulk OUT transfer complete This bit is one time programmable after reset like any other DCFG register bits."]
    #[inline(always)]
    pub fn endevoutnak(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - XCVRDLY Enables or disables delay between xcvr_sel and txvalid during device chirp"]
    #[inline(always)]
    pub fn xcvrdly(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Erratic Error Interrupt Mask"]
    #[inline(always)]
    pub fn erraticintmsk(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 17 - Worst-Case Inter-Packet Gap ISOC OUT Support (ipgisocSupt) This bit indicates that the controller supports the worst-case scenario of Rx followed by Rx Inter-Packet Gap (IPG) (32 bit times) as per the UTMI Specification for any token following an ISOC OUT token. Without this support, when any token follows an ISOC OUT token with the worst-case IPG, the controller does not detect the followed token. The worst-case IPG of the controller without this support depends on the AHB and PHY clock frequency."]
    #[inline(always)]
    pub fn ipgisocsupt(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 23 - Enable Scatter/gather DMA in device mode (DescDMA). When the Scatter/Gather DMA option selected during configuration of the RTL, the application can Set this bit during initialization to enable the Scatter/Gather DMA operation. Note: This bit must be modified only once after a reset. The following combinations are available for programming: - GAHBCFG.DMAEn=0,DCFG.DescDMA=0 => Slave mode - GAHBCFG.DMAEn=0,DCFG.DescDMA=1 => Invalid - GAHBCFG.DMAEn=1,DCFG.DescDMA=0 => Buffered DMA mode - GAHBCFG.DMAEn=1,DCFG.DescDMA=1 => Scatter/Gather DMA mode"]
    #[inline(always)]
    pub fn descdma(&mut self) -> crate::BitWriter<'_, DCFG_SPEC> {
        <crate::BitWriter<'_, DCFG_SPEC>>::new(self, 23)
    }
    #[doc = "Bits 24:25 - Periodic Scheduling Interval (PerSchIntvl) PerSchIntvl must be programmed for Scatter/Gather DMA mode. This field specifies the amount of time the Internal DMA engine must allocate for fetching periodic IN endpoint data. Based on the number of periodic endpoints, this value must be specified as 25,50 or 75% of (micro)Frame. - When any periodic endpoints are active, the internal DMA engine allocates the specified amount of time in fetching periodic IN endpoint data . - When no periodic endpoints are active, Then the internal DMA engine services non-periodic endpoints, ignoring this field. - After the specified time within a (micro)Frame, the DMA switches to fetching for non-periodic endpoints. -- 2'b00: 25% of (micro)Frame. -- 2'b01: 50% of (micro)Frame. -- 2'b10: 75% of (micro)Frame. -- 2'b11: Reserved. Reset: 2'b00"]
    #[inline(always)]
    pub fn perschintvl(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 2> {
        <crate::FieldWriter<'_, DCFG_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:31 - Resume Validation Period (ResValid) This field is effective only when DCFG.Ena32KHzSusp is set. It controls the resume period when the core resumes from suspend. The core counts for ResValid number of clock cycles to detect a valid resume when this bit is set"]
    #[inline(always)]
    pub fn resvalid(&mut self) -> crate::FieldWriter<'_, DCFG_SPEC, 6> {
        <crate::FieldWriter<'_, DCFG_SPEC, 6>>::new(self, 26)
    }
}
#[doc = "`DCFG` register"]
pub struct DCFG_SPEC;
unsafe impl crate::RegisterSpec for DCFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0802_0000;
}
