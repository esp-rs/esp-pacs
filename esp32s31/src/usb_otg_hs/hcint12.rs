#[doc = "Register `HCINT12` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HCINT12` writer"]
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
    #[doc = "Bit 0 - Transfer Completed (XferCompl) Transfer completed normally without any errors.This bit can be set only by the core and the application must write 1 to clear it. - For Scatter/Gather DMA mode, it indicates that current descriptor processing got completed with IOC bit set in its descriptor. - In non Scatter/Gather DMA mode, it indicates that Transfer completed normally without any errors."]
    #[inline(always)]
    pub fn xfercompl(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Channel Halted (ChHltd) In non Scatter/Gather DMA mode, it indicates the transfer completed abnormally either because of any USB transaction error or in response to disable request by the application or because of a completed transfer. In Scatter/gather DMA mode, this indicates that transfer completed due to any of the following - EOL being set in descriptor - AHB error - Excessive transaction errors - Babble - Stall"]
    #[inline(always)]
    pub fn chhltd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - AHB Error (AHBErr) This is generated only in Internal DMA mode when there is an AHB error during AHB read/write. The application can read the corresponding channel's DMA address register to get the error address. For details, see AHB Error Handling in the Programming Guide."]
    #[inline(always)]
    pub fn ahberr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - STALL Response Received Interrupt (STALL) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn stall(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NAK Response Received Interrupt (NAK) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn nak(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - ACK Response Received/Transmitted Interrupt (ACK) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn ack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - NYET Response Received Interrupt (NYET) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn nyet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Transaction Error (XactErr) Indicates one of the following errors occurred on the USB. - CRC check failure - Timeout - Bit stuff error - False EOP In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn xacterr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Babble Error (BblErr) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn bblerr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Frame Overrun (FrmOvrun). In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn frmovrun(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Data Toggle Error (DataTglErr).This bit can be set only by the core and the application must write 1 to clear it.In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core."]
    #[inline(always)]
    pub fn datatglerr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - BNA (Buffer Not Available) Interrupt (BNAIntr) This bit is valid only when Scatter/Gather DMA mode is enabled. The core generates this interrupt when the descriptor accessed is not ready for the Core to process. BNA is not generated for Isochronous channels. For non Scatter/Gather DMA mode, this bit is reserved."]
    #[inline(always)]
    pub fn bnaintr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Excessive Transaction Error (XCS_XACT_ERR) This bit is valid only when Scatter/Gather DMA mode is enabled. The core sets this bit when 3 consecutive transaction errors occurred on the USB bus. XCS_XACT_ERR is not generated for Isochronous channels. For non Scatter/Gather DMA mode, this bit is reserved."]
    #[inline(always)]
    pub fn xcs_xact_err(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Descriptor rollover interrupt (DESC_LST_ROLLIntr) This bit is valid only when Scatter/Gather DMA mode is enabled. The core sets this bit when the corresponding channel's descriptor list rolls over. For non Scatter/Gather DMA mode, this bit is reserved."]
    #[inline(always)]
    pub fn desc_lst_rollintr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Transfer Completed (XferCompl) Transfer completed normally without any errors.This bit can be set only by the core and the application must write 1 to clear it. - For Scatter/Gather DMA mode, it indicates that current descriptor processing got completed with IOC bit set in its descriptor. - In non Scatter/Gather DMA mode, it indicates that Transfer completed normally without any errors."]
    #[inline(always)]
    pub fn xfercompl(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Channel Halted (ChHltd) In non Scatter/Gather DMA mode, it indicates the transfer completed abnormally either because of any USB transaction error or in response to disable request by the application or because of a completed transfer. In Scatter/gather DMA mode, this indicates that transfer completed due to any of the following - EOL being set in descriptor - AHB error - Excessive transaction errors - Babble - Stall"]
    #[inline(always)]
    pub fn chhltd(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - AHB Error (AHBErr) This is generated only in Internal DMA mode when there is an AHB error during AHB read/write. The application can read the corresponding channel's DMA address register to get the error address. For details, see AHB Error Handling in the Programming Guide."]
    #[inline(always)]
    pub fn ahberr(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - STALL Response Received Interrupt (STALL) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn stall(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NAK Response Received Interrupt (NAK) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn nak(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - ACK Response Received/Transmitted Interrupt (ACK) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn ack(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - NYET Response Received Interrupt (NYET) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn nyet(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Transaction Error (XactErr) Indicates one of the following errors occurred on the USB. - CRC check failure - Timeout - Bit stuff error - False EOP In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core.This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn xacterr(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Babble Error (BblErr) In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn bblerr(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Frame Overrun (FrmOvrun). In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core. This bit can be set only by the core and the application must write 1 to clear it."]
    #[inline(always)]
    pub fn frmovrun(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Data Toggle Error (DataTglErr).This bit can be set only by the core and the application must write 1 to clear it.In Scatter/Gather DMA mode, the interrupt due to this bit is masked in the core."]
    #[inline(always)]
    pub fn datatglerr(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - BNA (Buffer Not Available) Interrupt (BNAIntr) This bit is valid only when Scatter/Gather DMA mode is enabled. The core generates this interrupt when the descriptor accessed is not ready for the Core to process. BNA is not generated for Isochronous channels. For non Scatter/Gather DMA mode, this bit is reserved."]
    #[inline(always)]
    pub fn bnaintr(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Excessive Transaction Error (XCS_XACT_ERR) This bit is valid only when Scatter/Gather DMA mode is enabled. The core sets this bit when 3 consecutive transaction errors occurred on the USB bus. XCS_XACT_ERR is not generated for Isochronous channels. For non Scatter/Gather DMA mode, this bit is reserved."]
    #[inline(always)]
    pub fn xcs_xact_err(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Descriptor rollover interrupt (DESC_LST_ROLLIntr) This bit is valid only when Scatter/Gather DMA mode is enabled. The core sets this bit when the corresponding channel's descriptor list rolls over. For non Scatter/Gather DMA mode, this bit is reserved."]
    #[inline(always)]
    pub fn desc_lst_rollintr(&mut self) -> crate::BitWriter<'_, HCINT12_SPEC> {
        <crate::BitWriter<'_, HCINT12_SPEC>>::new(self, 13)
    }
}
#[doc = "`HCINT12` register"]
pub struct HCINT12_SPEC;
unsafe impl crate::RegisterSpec for HCINT12_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
