#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - The OTG Control and Status register controls the behavior and reflects the status of the OTG function of the controller."]
    #[inline(always)]
    pub const fn gotgctl(self) -> GOTGCTL {
        unsafe { <GOTGCTL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - The application reads this register whenever there is an OTG interrupt and clears the bits in this register to clear the OTG interrupt."]
    #[inline(always)]
    pub const fn gotgint(self) -> GOTGINT {
        unsafe { <GOTGINT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - This register can be used to configure the core after power-on or a change in mode. This register mainly contains AHB system-related configuration parameters. Do not change this register after the initial programming. The application must program this register before starting any transactions on either the AHB or the USB."]
    #[inline(always)]
    pub const fn gahbcfg(self) -> GAHBCFG {
        unsafe { <GAHBCFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - This register can be used to configure the core after power-on or when changing to Host mode or Device mode. It contains USB and USB-PHY related configuration parameters. The application must program this register before starting any transactions on either the AHB or the USB. If you are using the HSIC interface, HSIC PHY must be in reset while programming this register. Do not make changes to this register after the initial programming."]
    #[inline(always)]
    pub const fn gusbcfg(self) -> GUSBCFG {
        unsafe { <GUSBCFG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - The application uses this register to reset various hardware features inside the controller."]
    #[inline(always)]
    pub const fn grstctl(self) -> GRSTCTL {
        unsafe { <GRSTCTL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 to the bit. The FIFO status interrupts are read only; once software reads from or writes to the FIFO while servicing these interrupts, FIFO interrupt conditions are cleared automatically. The application must clear the GINTSTS register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization. Note: Read the reset value of GINTSTS.CurMod only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
    #[inline(always)]
    pub const fn gintsts(self) -> GINTSTS {
        unsafe { <GINTSTS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - This register works with the Interrupt Register (GINTSTS) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode."]
    #[inline(always)]
    pub const fn gintmsk(self) -> GINTMSK {
        unsafe { <GINTMSK>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - A read to the Receive Status Debug Read register returns the contents of the top of the Receive FIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status read when the receive FIFO is empty and returns a value of 32'h0000_0000. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation."]
    #[inline(always)]
    pub const fn grxstsr(self) -> GRXSTSR {
        unsafe { <GRXSTSR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - A read to the Receive Status Read and Pop register returns the contents of the top of the Receive FIFO and additionally pops the top data entry out of the RxFIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status pop/read when the receive FIFO is empty and returns a value of 32'h0000_0000. The application must only pop the Receive Status FIFO when the Receive FIFO Non-Empty bit of the Core Interrupt register (GINTSTS.RxFLvl) is asserted. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation."]
    #[inline(always)]
    pub const fn grxstsp(self) -> GRXSTSP {
        unsafe { <GRXSTSP>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - The application can program the RAM size that must be allocated to the RxFIFO."]
    #[inline(always)]
    pub const fn grxfsiz(self) -> GRXFSIZ {
        unsafe { <GRXFSIZ>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - The application can program the RAM size and the memory start address for the Non-periodic TxFIFO Note: The fields of this register change depending on host or device mode."]
    #[inline(always)]
    pub const fn gnptxfsiz(self) -> GNPTXFSIZ {
        unsafe { <GNPTXFSIZ>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - In Device mode, this register is valid only in Shared FIFO operation. This read-only register contains the free space information for the Non-periodic TxFIFO and the Non-periodic Transmit Request Queue."]
    #[inline(always)]
    pub const fn gnptxsts(self) -> GNPTXSTS {
        unsafe { <GNPTXSTS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x34 - The application can use this register to access PHY registers. It is implemented only if Enable PHY Vendor Control Interface was selected during coreConsultant configuration (parameter OTG_VENDOR_CTL_INTERFACE = 1). For a UTMI+ PHY, the DWC_otg core uses the UTMI+ Vendor Control interface for PHY register access. For a ULPI PHY, the core uses the ULPI interface for PHY register access. The application sets Vendor Control register for PHY register access and times the PHY register access. The application polls the VStatus Done bit in this register for the completion of the PHY register access."]
    #[inline(always)]
    pub const fn gpvndctl(self) -> GPVNDCTL {
        unsafe { <GPVNDCTL>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x40 - This read-only register contains the release number of the core being used."]
    #[inline(always)]
    pub const fn gsnpsid(self) -> GSNPSID {
        unsafe { <GSNPSID>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - This register contains the logical endpoint direction(s) selected using coreConsultant."]
    #[inline(always)]
    pub const fn ghwcfg1(self) -> GHWCFG1 {
        unsafe { <GHWCFG1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - This register contains configuration options selected using coreConsultant."]
    #[inline(always)]
    pub const fn ghwcfg2(self) -> GHWCFG2 {
        unsafe { <GHWCFG2>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - This register contains configuration options selected using coreConsultant."]
    #[inline(always)]
    pub const fn ghwcfg3(self) -> GHWCFG3 {
        unsafe { <GHWCFG3>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - This register contains configuration options selected using coreConsultant. Note: Bit \\[31\\] is available only when Scatter/Gather DMA mode is enabled. When Scatter/Gather DMA mode is disabled, this field is reserved."]
    #[inline(always)]
    pub const fn ghwcfg4(self) -> GHWCFG4 {
        unsafe { <GHWCFG4>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x5c - Register to configure the DFIFOs for the controller."]
    #[inline(always)]
    pub const fn gdfifocfg(self) -> GDFIFOCFG {
        unsafe { <GDFIFOCFG>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x68 - This register works with the Interrupt Register (GINTSTS2) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS2 register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode."]
    #[inline(always)]
    pub const fn gintmsk2(self) -> GINTMSK2 {
        unsafe { <GINTMSK2>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 to the bit. The application must clear the GINTSTS2 register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization."]
    #[inline(always)]
    pub const fn gintsts2(self) -> GINTSTS2 {
        unsafe { <GINTSTS2>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x100 - This register holds the size and the memory start address of the Periodic TxFIFO. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
    #[inline(always)]
    pub const fn hptxfsiz(self) -> HPTXFSIZ {
        unsafe { <HPTXFSIZ>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf1(self) -> DIEPTXF1 {
        unsafe { <DIEPTXF1>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf2(self) -> DIEPTXF2 {
        unsafe { <DIEPTXF2>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf3(self) -> DIEPTXF3 {
        unsafe { <DIEPTXF3>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf4(self) -> DIEPTXF4 {
        unsafe { <DIEPTXF4>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf5(self) -> DIEPTXF5 {
        unsafe { <DIEPTXF5>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf6(self) -> DIEPTXF6 {
        unsafe { <DIEPTXF6>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf7(self) -> DIEPTXF7 {
        unsafe { <DIEPTXF7>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x400 - This register is used to configure the controller in Host mode."]
    #[inline(always)]
    pub const fn hcfg(self) -> HCFG {
        unsafe { <HCFG>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - This register is used to control the interval between two consecutive SOFs."]
    #[inline(always)]
    pub const fn hfir(self) -> HFIR {
        unsafe { <HFIR>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - This register indicates the current frame number. It also indicates the time remaining (in terms of the number of PHY clocks) in the current (micro)frame. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only when the PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
    #[inline(always)]
    pub const fn hfnum(self) -> HFNUM {
        unsafe { <HFNUM>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x410 - This register contains information about the Periodic Transmit Queue in the Host controller."]
    #[inline(always)]
    pub const fn hptxsts(self) -> HPTXSTS {
        unsafe { <HPTXSTS>::from_ptr(self.ptr.wrapping_add(1040).cast()) }
    }
    #[doc = "0x414 - When a significant event occurs on a channel, the Host All Channels Interrupt register interrupts the application using the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt). This is shown in the Interrupt Hierarchy figure in the databook. There is one interrupt bit per channel, up to a maximum of 16 bits. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Host Channel-n Interrupt register."]
    #[inline(always)]
    pub const fn haint(self) -> HAINT {
        unsafe { <HAINT>::from_ptr(self.ptr.wrapping_add(1044).cast()) }
    }
    #[doc = "0x418 - The Host All Channel Interrupt Mask register works with the Host All Channel Interrupt register to interrupt the application when an event occurs on a channel. There is one interrupt mask bit per channel, up to a maximum of 16 bits."]
    #[inline(always)]
    pub const fn haintmsk(self) -> HAINTMSK {
        unsafe { <HAINTMSK>::from_ptr(self.ptr.wrapping_add(1048).cast()) }
    }
    #[doc = "0x41c - This register is present only in case of Scatter/Gather DMA. It is implemented as flops. This register holds the starting address of the Frame list information."]
    #[inline(always)]
    pub const fn hflbaddr(self) -> HFLBADDR {
        unsafe { <HFLBADDR>::from_ptr(self.ptr.wrapping_add(1052).cast()) }
    }
    #[doc = "0x440 - This register is available only in Host mode. Currently, the OTG Host supports only one port. A single register holds USB port-related information such as USB reset, enable, suspend, resume, connect status, and test mode for each port. It is shown in the Interrupt Hierarchy figure in the databook. The R_SS_WC bits in this register can trigger an interrupt to the application through the Host Port Interrupt bit of the Core Interrupt register (GINTSTS.PrtInt). On a Port Interrupt, the application must read this register and clear the bit that caused the interrupt. For the R_SS_WC bits, the application must write a 1 to the bit to clear the interrupt."]
    #[inline(always)]
    pub const fn hprt(self) -> HPRT {
        unsafe { <HPRT>::from_ptr(self.ptr.wrapping_add(1088).cast()) }
    }
    #[doc = "0x500 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar0(self) -> HCCHAR0 {
        unsafe { <HCCHAR0>::from_ptr(self.ptr.wrapping_add(1280).cast()) }
    }
    #[doc = "0x504 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt0(self) -> HCSPLT0 {
        unsafe { <HCSPLT0>::from_ptr(self.ptr.wrapping_add(1284).cast()) }
    }
    #[doc = "0x508 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint0(self) -> HCINT0 {
        unsafe { <HCINT0>::from_ptr(self.ptr.wrapping_add(1288).cast()) }
    }
    #[doc = "0x50c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk0(self) -> HCINTMSK0 {
        unsafe { <HCINTMSK0>::from_ptr(self.ptr.wrapping_add(1292).cast()) }
    }
    #[doc = "0x510 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz0(self) -> HCTSIZ0 {
        unsafe { <HCTSIZ0>::from_ptr(self.ptr.wrapping_add(1296).cast()) }
    }
    #[doc = "0x514 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma0(self) -> HCDMA0 {
        unsafe { <HCDMA0>::from_ptr(self.ptr.wrapping_add(1300).cast()) }
    }
    #[doc = "0x51c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab0(self) -> HCDMAB0 {
        unsafe { <HCDMAB0>::from_ptr(self.ptr.wrapping_add(1308).cast()) }
    }
    #[doc = "0x520 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar1(self) -> HCCHAR1 {
        unsafe { <HCCHAR1>::from_ptr(self.ptr.wrapping_add(1312).cast()) }
    }
    #[doc = "0x524 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt1(self) -> HCSPLT1 {
        unsafe { <HCSPLT1>::from_ptr(self.ptr.wrapping_add(1316).cast()) }
    }
    #[doc = "0x528 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint1(self) -> HCINT1 {
        unsafe { <HCINT1>::from_ptr(self.ptr.wrapping_add(1320).cast()) }
    }
    #[doc = "0x52c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk1(self) -> HCINTMSK1 {
        unsafe { <HCINTMSK1>::from_ptr(self.ptr.wrapping_add(1324).cast()) }
    }
    #[doc = "0x530 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz1(self) -> HCTSIZ1 {
        unsafe { <HCTSIZ1>::from_ptr(self.ptr.wrapping_add(1328).cast()) }
    }
    #[doc = "0x534 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma1(self) -> HCDMA1 {
        unsafe { <HCDMA1>::from_ptr(self.ptr.wrapping_add(1332).cast()) }
    }
    #[doc = "0x53c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab1(self) -> HCDMAB1 {
        unsafe { <HCDMAB1>::from_ptr(self.ptr.wrapping_add(1340).cast()) }
    }
    #[doc = "0x540 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar2(self) -> HCCHAR2 {
        unsafe { <HCCHAR2>::from_ptr(self.ptr.wrapping_add(1344).cast()) }
    }
    #[doc = "0x544 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt2(self) -> HCSPLT2 {
        unsafe { <HCSPLT2>::from_ptr(self.ptr.wrapping_add(1348).cast()) }
    }
    #[doc = "0x548 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint2(self) -> HCINT2 {
        unsafe { <HCINT2>::from_ptr(self.ptr.wrapping_add(1352).cast()) }
    }
    #[doc = "0x54c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk2(self) -> HCINTMSK2 {
        unsafe { <HCINTMSK2>::from_ptr(self.ptr.wrapping_add(1356).cast()) }
    }
    #[doc = "0x550 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz2(self) -> HCTSIZ2 {
        unsafe { <HCTSIZ2>::from_ptr(self.ptr.wrapping_add(1360).cast()) }
    }
    #[doc = "0x554 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma2(self) -> HCDMA2 {
        unsafe { <HCDMA2>::from_ptr(self.ptr.wrapping_add(1364).cast()) }
    }
    #[doc = "0x55c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab2(self) -> HCDMAB2 {
        unsafe { <HCDMAB2>::from_ptr(self.ptr.wrapping_add(1372).cast()) }
    }
    #[doc = "0x560 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar3(self) -> HCCHAR3 {
        unsafe { <HCCHAR3>::from_ptr(self.ptr.wrapping_add(1376).cast()) }
    }
    #[doc = "0x564 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt3(self) -> HCSPLT3 {
        unsafe { <HCSPLT3>::from_ptr(self.ptr.wrapping_add(1380).cast()) }
    }
    #[doc = "0x568 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint3(self) -> HCINT3 {
        unsafe { <HCINT3>::from_ptr(self.ptr.wrapping_add(1384).cast()) }
    }
    #[doc = "0x56c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk3(self) -> HCINTMSK3 {
        unsafe { <HCINTMSK3>::from_ptr(self.ptr.wrapping_add(1388).cast()) }
    }
    #[doc = "0x570 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz3(self) -> HCTSIZ3 {
        unsafe { <HCTSIZ3>::from_ptr(self.ptr.wrapping_add(1392).cast()) }
    }
    #[doc = "0x574 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma3(self) -> HCDMA3 {
        unsafe { <HCDMA3>::from_ptr(self.ptr.wrapping_add(1396).cast()) }
    }
    #[doc = "0x57c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab3(self) -> HCDMAB3 {
        unsafe { <HCDMAB3>::from_ptr(self.ptr.wrapping_add(1404).cast()) }
    }
    #[doc = "0x580 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar4(self) -> HCCHAR4 {
        unsafe { <HCCHAR4>::from_ptr(self.ptr.wrapping_add(1408).cast()) }
    }
    #[doc = "0x584 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt4(self) -> HCSPLT4 {
        unsafe { <HCSPLT4>::from_ptr(self.ptr.wrapping_add(1412).cast()) }
    }
    #[doc = "0x588 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint4(self) -> HCINT4 {
        unsafe { <HCINT4>::from_ptr(self.ptr.wrapping_add(1416).cast()) }
    }
    #[doc = "0x58c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk4(self) -> HCINTMSK4 {
        unsafe { <HCINTMSK4>::from_ptr(self.ptr.wrapping_add(1420).cast()) }
    }
    #[doc = "0x590 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz4(self) -> HCTSIZ4 {
        unsafe { <HCTSIZ4>::from_ptr(self.ptr.wrapping_add(1424).cast()) }
    }
    #[doc = "0x594 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma4(self) -> HCDMA4 {
        unsafe { <HCDMA4>::from_ptr(self.ptr.wrapping_add(1428).cast()) }
    }
    #[doc = "0x59c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab4(self) -> HCDMAB4 {
        unsafe { <HCDMAB4>::from_ptr(self.ptr.wrapping_add(1436).cast()) }
    }
    #[doc = "0x5a0 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar5(self) -> HCCHAR5 {
        unsafe { <HCCHAR5>::from_ptr(self.ptr.wrapping_add(1440).cast()) }
    }
    #[doc = "0x5a4 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt5(self) -> HCSPLT5 {
        unsafe { <HCSPLT5>::from_ptr(self.ptr.wrapping_add(1444).cast()) }
    }
    #[doc = "0x5a8 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint5(self) -> HCINT5 {
        unsafe { <HCINT5>::from_ptr(self.ptr.wrapping_add(1448).cast()) }
    }
    #[doc = "0x5ac - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk5(self) -> HCINTMSK5 {
        unsafe { <HCINTMSK5>::from_ptr(self.ptr.wrapping_add(1452).cast()) }
    }
    #[doc = "0x5b0 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz5(self) -> HCTSIZ5 {
        unsafe { <HCTSIZ5>::from_ptr(self.ptr.wrapping_add(1456).cast()) }
    }
    #[doc = "0x5b4 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma5(self) -> HCDMA5 {
        unsafe { <HCDMA5>::from_ptr(self.ptr.wrapping_add(1460).cast()) }
    }
    #[doc = "0x5bc - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab5(self) -> HCDMAB5 {
        unsafe { <HCDMAB5>::from_ptr(self.ptr.wrapping_add(1468).cast()) }
    }
    #[doc = "0x5c0 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar6(self) -> HCCHAR6 {
        unsafe { <HCCHAR6>::from_ptr(self.ptr.wrapping_add(1472).cast()) }
    }
    #[doc = "0x5c4 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt6(self) -> HCSPLT6 {
        unsafe { <HCSPLT6>::from_ptr(self.ptr.wrapping_add(1476).cast()) }
    }
    #[doc = "0x5c8 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint6(self) -> HCINT6 {
        unsafe { <HCINT6>::from_ptr(self.ptr.wrapping_add(1480).cast()) }
    }
    #[doc = "0x5cc - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk6(self) -> HCINTMSK6 {
        unsafe { <HCINTMSK6>::from_ptr(self.ptr.wrapping_add(1484).cast()) }
    }
    #[doc = "0x5d0 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz6(self) -> HCTSIZ6 {
        unsafe { <HCTSIZ6>::from_ptr(self.ptr.wrapping_add(1488).cast()) }
    }
    #[doc = "0x5d4 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma6(self) -> HCDMA6 {
        unsafe { <HCDMA6>::from_ptr(self.ptr.wrapping_add(1492).cast()) }
    }
    #[doc = "0x5dc - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab6(self) -> HCDMAB6 {
        unsafe { <HCDMAB6>::from_ptr(self.ptr.wrapping_add(1500).cast()) }
    }
    #[doc = "0x5e0 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar7(self) -> HCCHAR7 {
        unsafe { <HCCHAR7>::from_ptr(self.ptr.wrapping_add(1504).cast()) }
    }
    #[doc = "0x5e4 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt7(self) -> HCSPLT7 {
        unsafe { <HCSPLT7>::from_ptr(self.ptr.wrapping_add(1508).cast()) }
    }
    #[doc = "0x5e8 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint7(self) -> HCINT7 {
        unsafe { <HCINT7>::from_ptr(self.ptr.wrapping_add(1512).cast()) }
    }
    #[doc = "0x5ec - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk7(self) -> HCINTMSK7 {
        unsafe { <HCINTMSK7>::from_ptr(self.ptr.wrapping_add(1516).cast()) }
    }
    #[doc = "0x5f0 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz7(self) -> HCTSIZ7 {
        unsafe { <HCTSIZ7>::from_ptr(self.ptr.wrapping_add(1520).cast()) }
    }
    #[doc = "0x5f4 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma7(self) -> HCDMA7 {
        unsafe { <HCDMA7>::from_ptr(self.ptr.wrapping_add(1524).cast()) }
    }
    #[doc = "0x5fc - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab7(self) -> HCDMAB7 {
        unsafe { <HCDMAB7>::from_ptr(self.ptr.wrapping_add(1532).cast()) }
    }
    #[doc = "0x600 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar8(self) -> HCCHAR8 {
        unsafe { <HCCHAR8>::from_ptr(self.ptr.wrapping_add(1536).cast()) }
    }
    #[doc = "0x604 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt8(self) -> HCSPLT8 {
        unsafe { <HCSPLT8>::from_ptr(self.ptr.wrapping_add(1540).cast()) }
    }
    #[doc = "0x608 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint8(self) -> HCINT8 {
        unsafe { <HCINT8>::from_ptr(self.ptr.wrapping_add(1544).cast()) }
    }
    #[doc = "0x60c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk8(self) -> HCINTMSK8 {
        unsafe { <HCINTMSK8>::from_ptr(self.ptr.wrapping_add(1548).cast()) }
    }
    #[doc = "0x610 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz8(self) -> HCTSIZ8 {
        unsafe { <HCTSIZ8>::from_ptr(self.ptr.wrapping_add(1552).cast()) }
    }
    #[doc = "0x614 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma8(self) -> HCDMA8 {
        unsafe { <HCDMA8>::from_ptr(self.ptr.wrapping_add(1556).cast()) }
    }
    #[doc = "0x61c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab8(self) -> HCDMAB8 {
        unsafe { <HCDMAB8>::from_ptr(self.ptr.wrapping_add(1564).cast()) }
    }
    #[doc = "0x620 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar9(self) -> HCCHAR9 {
        unsafe { <HCCHAR9>::from_ptr(self.ptr.wrapping_add(1568).cast()) }
    }
    #[doc = "0x624 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt9(self) -> HCSPLT9 {
        unsafe { <HCSPLT9>::from_ptr(self.ptr.wrapping_add(1572).cast()) }
    }
    #[doc = "0x628 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint9(self) -> HCINT9 {
        unsafe { <HCINT9>::from_ptr(self.ptr.wrapping_add(1576).cast()) }
    }
    #[doc = "0x62c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk9(self) -> HCINTMSK9 {
        unsafe { <HCINTMSK9>::from_ptr(self.ptr.wrapping_add(1580).cast()) }
    }
    #[doc = "0x630 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz9(self) -> HCTSIZ9 {
        unsafe { <HCTSIZ9>::from_ptr(self.ptr.wrapping_add(1584).cast()) }
    }
    #[doc = "0x634 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma9(self) -> HCDMA9 {
        unsafe { <HCDMA9>::from_ptr(self.ptr.wrapping_add(1588).cast()) }
    }
    #[doc = "0x63c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab9(self) -> HCDMAB9 {
        unsafe { <HCDMAB9>::from_ptr(self.ptr.wrapping_add(1596).cast()) }
    }
    #[doc = "0x640 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar10(self) -> HCCHAR10 {
        unsafe { <HCCHAR10>::from_ptr(self.ptr.wrapping_add(1600).cast()) }
    }
    #[doc = "0x644 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt10(self) -> HCSPLT10 {
        unsafe { <HCSPLT10>::from_ptr(self.ptr.wrapping_add(1604).cast()) }
    }
    #[doc = "0x648 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint10(self) -> HCINT10 {
        unsafe { <HCINT10>::from_ptr(self.ptr.wrapping_add(1608).cast()) }
    }
    #[doc = "0x64c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk10(self) -> HCINTMSK10 {
        unsafe { <HCINTMSK10>::from_ptr(self.ptr.wrapping_add(1612).cast()) }
    }
    #[doc = "0x650 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz10(self) -> HCTSIZ10 {
        unsafe { <HCTSIZ10>::from_ptr(self.ptr.wrapping_add(1616).cast()) }
    }
    #[doc = "0x654 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma10(self) -> HCDMA10 {
        unsafe { <HCDMA10>::from_ptr(self.ptr.wrapping_add(1620).cast()) }
    }
    #[doc = "0x65c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab10(self) -> HCDMAB10 {
        unsafe { <HCDMAB10>::from_ptr(self.ptr.wrapping_add(1628).cast()) }
    }
    #[doc = "0x660 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar11(self) -> HCCHAR11 {
        unsafe { <HCCHAR11>::from_ptr(self.ptr.wrapping_add(1632).cast()) }
    }
    #[doc = "0x664 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt11(self) -> HCSPLT11 {
        unsafe { <HCSPLT11>::from_ptr(self.ptr.wrapping_add(1636).cast()) }
    }
    #[doc = "0x668 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint11(self) -> HCINT11 {
        unsafe { <HCINT11>::from_ptr(self.ptr.wrapping_add(1640).cast()) }
    }
    #[doc = "0x66c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk11(self) -> HCINTMSK11 {
        unsafe { <HCINTMSK11>::from_ptr(self.ptr.wrapping_add(1644).cast()) }
    }
    #[doc = "0x670 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz11(self) -> HCTSIZ11 {
        unsafe { <HCTSIZ11>::from_ptr(self.ptr.wrapping_add(1648).cast()) }
    }
    #[doc = "0x674 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma11(self) -> HCDMA11 {
        unsafe { <HCDMA11>::from_ptr(self.ptr.wrapping_add(1652).cast()) }
    }
    #[doc = "0x67c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab11(self) -> HCDMAB11 {
        unsafe { <HCDMAB11>::from_ptr(self.ptr.wrapping_add(1660).cast()) }
    }
    #[doc = "0x680 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar12(self) -> HCCHAR12 {
        unsafe { <HCCHAR12>::from_ptr(self.ptr.wrapping_add(1664).cast()) }
    }
    #[doc = "0x684 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt12(self) -> HCSPLT12 {
        unsafe { <HCSPLT12>::from_ptr(self.ptr.wrapping_add(1668).cast()) }
    }
    #[doc = "0x688 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint12(self) -> HCINT12 {
        unsafe { <HCINT12>::from_ptr(self.ptr.wrapping_add(1672).cast()) }
    }
    #[doc = "0x68c - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk12(self) -> HCINTMSK12 {
        unsafe { <HCINTMSK12>::from_ptr(self.ptr.wrapping_add(1676).cast()) }
    }
    #[doc = "0x690 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz12(self) -> HCTSIZ12 {
        unsafe { <HCTSIZ12>::from_ptr(self.ptr.wrapping_add(1680).cast()) }
    }
    #[doc = "0x694 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma12(self) -> HCDMA12 {
        unsafe { <HCDMA12>::from_ptr(self.ptr.wrapping_add(1684).cast()) }
    }
    #[doc = "0x69c - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab12(self) -> HCDMAB12 {
        unsafe { <HCDMAB12>::from_ptr(self.ptr.wrapping_add(1692).cast()) }
    }
    #[doc = "0x6a0 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar13(self) -> HCCHAR13 {
        unsafe { <HCCHAR13>::from_ptr(self.ptr.wrapping_add(1696).cast()) }
    }
    #[doc = "0x6a4 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt13(self) -> HCSPLT13 {
        unsafe { <HCSPLT13>::from_ptr(self.ptr.wrapping_add(1700).cast()) }
    }
    #[doc = "0x6a8 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint13(self) -> HCINT13 {
        unsafe { <HCINT13>::from_ptr(self.ptr.wrapping_add(1704).cast()) }
    }
    #[doc = "0x6ac - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk13(self) -> HCINTMSK13 {
        unsafe { <HCINTMSK13>::from_ptr(self.ptr.wrapping_add(1708).cast()) }
    }
    #[doc = "0x6b0 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz13(self) -> HCTSIZ13 {
        unsafe { <HCTSIZ13>::from_ptr(self.ptr.wrapping_add(1712).cast()) }
    }
    #[doc = "0x6b4 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma13(self) -> HCDMA13 {
        unsafe { <HCDMA13>::from_ptr(self.ptr.wrapping_add(1716).cast()) }
    }
    #[doc = "0x6bc - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab13(self) -> HCDMAB13 {
        unsafe { <HCDMAB13>::from_ptr(self.ptr.wrapping_add(1724).cast()) }
    }
    #[doc = "0x6c0 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar14(self) -> HCCHAR14 {
        unsafe { <HCCHAR14>::from_ptr(self.ptr.wrapping_add(1728).cast()) }
    }
    #[doc = "0x6c4 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt14(self) -> HCSPLT14 {
        unsafe { <HCSPLT14>::from_ptr(self.ptr.wrapping_add(1732).cast()) }
    }
    #[doc = "0x6c8 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint14(self) -> HCINT14 {
        unsafe { <HCINT14>::from_ptr(self.ptr.wrapping_add(1736).cast()) }
    }
    #[doc = "0x6cc - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk14(self) -> HCINTMSK14 {
        unsafe { <HCINTMSK14>::from_ptr(self.ptr.wrapping_add(1740).cast()) }
    }
    #[doc = "0x6d0 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz14(self) -> HCTSIZ14 {
        unsafe { <HCTSIZ14>::from_ptr(self.ptr.wrapping_add(1744).cast()) }
    }
    #[doc = "0x6d4 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma14(self) -> HCDMA14 {
        unsafe { <HCDMA14>::from_ptr(self.ptr.wrapping_add(1748).cast()) }
    }
    #[doc = "0x6dc - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab14(self) -> HCDMAB14 {
        unsafe { <HCDMAB14>::from_ptr(self.ptr.wrapping_add(1756).cast()) }
    }
    #[doc = "0x6e0 - This register contains the characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcchar15(self) -> HCCHAR15 {
        unsafe { <HCCHAR15>::from_ptr(self.ptr.wrapping_add(1760).cast()) }
    }
    #[doc = "0x6e4 - This register contains the Split characteristics of the Host Channel."]
    #[inline(always)]
    pub const fn hcsplt15(self) -> HCSPLT15 {
        unsafe { <HCSPLT15>::from_ptr(self.ptr.wrapping_add(1764).cast()) }
    }
    #[doc = "0x6e8 - This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint15(self) -> HCINT15 {
        unsafe { <HCINT15>::from_ptr(self.ptr.wrapping_add(1768).cast()) }
    }
    #[doc = "0x6ec - This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk15(self) -> HCINTMSK15 {
        unsafe { <HCINTMSK15>::from_ptr(self.ptr.wrapping_add(1772).cast()) }
    }
    #[doc = "0x6f0 - This register reflects the transfer size for the Host Channel."]
    #[inline(always)]
    pub const fn hctsiz15(self) -> HCTSIZ15 {
        unsafe { <HCTSIZ15>::from_ptr(self.ptr.wrapping_add(1776).cast()) }
    }
    #[doc = "0x6f4 - This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma15(self) -> HCDMA15 {
        unsafe { <HCDMA15>::from_ptr(self.ptr.wrapping_add(1780).cast()) }
    }
    #[doc = "0x6fc - This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab15(self) -> HCDMAB15 {
        unsafe { <HCDMAB15>::from_ptr(self.ptr.wrapping_add(1788).cast()) }
    }
    #[doc = "0x800 - This register configures the core in Device mode after power-on or after certain control commands or enumeration. Do not make changes to this register after initial programming."]
    #[inline(always)]
    pub const fn dcfg(self) -> DCFG {
        unsafe { <DCFG>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - This register is used to control the characteristics of the Device controller."]
    #[inline(always)]
    pub const fn dctl(self) -> DCTL {
        unsafe { <DCTL>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - This register indicates the status of the core with respect to USB-related events. It must be read on interrupts from Device All Interrupts (DAINT) register."]
    #[inline(always)]
    pub const fn dsts(self) -> DSTS {
        unsafe { <DSTS>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x810 - This register works with each of the Device IN Endpoint Interrupt (DIEPINTn) registers for all endpoints to generate an interrupt per IN endpoint. The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing to the corresponding bit in this register. Status bits are masked by default."]
    #[inline(always)]
    pub const fn diepmsk(self) -> DIEPMSK {
        unsafe { <DIEPMSK>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - This register works with each of the Device OUT Endpoint Interrupt (DOEPINTn) registers for all endpoints to generate an interrupt per OUT endpoint. The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing into the corresponding bit in this register. Status bits are masked by default."]
    #[inline(always)]
    pub const fn doepmsk(self) -> DOEPMSK {
        unsafe { <DOEPMSK>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - When a significant event occurs on an endpoint, a Device All Endpoints Interrupt register interrupts the application using the Device OUT Endpoints Interrupt bit or Device IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively). This is shown in Figure 5-2. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn)."]
    #[inline(always)]
    pub const fn daint(self) -> DAINT {
        unsafe { <DAINT>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
    #[doc = "0x81c - The Device Endpoint Interrupt Mask register works with the Device Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device All Endpoints Interrupt (DAINT) register bit corresponding to that interrupt is still set."]
    #[inline(always)]
    pub const fn daintmsk(self) -> DAINTMSK {
        unsafe { <DAINTMSK>::from_ptr(self.ptr.wrapping_add(2076).cast()) }
    }
    #[doc = "0x828 - This register specifies the VBUS discharge time after VBUS pulsing during SRP."]
    #[inline(always)]
    pub const fn dvbusdis(self) -> DVBUSDIS {
        unsafe { <DVBUSDIS>::from_ptr(self.ptr.wrapping_add(2088).cast()) }
    }
    #[doc = "0x82c - This register contains the VBUS pulsing time during SRP."]
    #[inline(always)]
    pub const fn dvbuspulse(self) -> DVBUSPULSE {
        unsafe { <DVBUSPULSE>::from_ptr(self.ptr.wrapping_add(2092).cast()) }
    }
    #[doc = "0x830 - This register contains the Receive and Transmit Threshold characteristics of the Device controller."]
    #[inline(always)]
    pub const fn dthrctl(self) -> DTHRCTL {
        unsafe { <DTHRCTL>::from_ptr(self.ptr.wrapping_add(2096).cast()) }
    }
    #[doc = "0x834 - This register is valid only in Dedicated FIFO operation (OTG_EN_DED_TX_FIFO = 1). This register is used to control the IN endpoint FIFO empty interrupt generation (DIEPINTn.TxfEmp)."]
    #[inline(always)]
    pub const fn diepempmsk(self) -> DIEPEMPMSK {
        unsafe { <DIEPEMPMSK>::from_ptr(self.ptr.wrapping_add(2100).cast()) }
    }
    #[doc = "0x838 - This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT on page 121=1. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn). The interrupt is automatically cleared once the DOEPINTn/DIEPINTn interrupt is cleared by the application."]
    #[inline(always)]
    pub const fn deachint(self) -> DEACHINT {
        unsafe { <DEACHINT>::from_ptr(self.ptr.wrapping_add(2104).cast()) }
    }
    #[doc = "0x83c - This register is available only when parameter OTG_MULTI_PROC_INTRPT=1. The Device Each Endpoint Interrupt Mask register works with the Device Each Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device Each Endpoints Interrupt (DEACHINT) register bit corresponding to that interrupt remains set."]
    #[inline(always)]
    pub const fn deachintmsk(self) -> DEACHINTMSK {
        unsafe { <DEACHINTMSK>::from_ptr(self.ptr.wrapping_add(2108).cast()) }
    }
    #[doc = "0x840 - This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT on page 121=1. These registers are endpoint-specific mask registers for (DIEPINTn). The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing 0 to the corresponding bit in this register. Status bits are masked by default. - Mask interrupt: 1'b0 - Unmask interrupt: 1'b1"]
    #[inline(always)]
    pub const fn diepeachmsk0(self) -> DIEPEACHMSK0 {
        unsafe { <DIEPEACHMSK0>::from_ptr(self.ptr.wrapping_add(2112).cast()) }
    }
    #[doc = "0x844 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk1(self) -> DIEPEACHMSK1 {
        unsafe { <DIEPEACHMSK1>::from_ptr(self.ptr.wrapping_add(2116).cast()) }
    }
    #[doc = "0x848 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk2(self) -> DIEPEACHMSK2 {
        unsafe { <DIEPEACHMSK2>::from_ptr(self.ptr.wrapping_add(2120).cast()) }
    }
    #[doc = "0x84c - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk3(self) -> DIEPEACHMSK3 {
        unsafe { <DIEPEACHMSK3>::from_ptr(self.ptr.wrapping_add(2124).cast()) }
    }
    #[doc = "0x850 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk4(self) -> DIEPEACHMSK4 {
        unsafe { <DIEPEACHMSK4>::from_ptr(self.ptr.wrapping_add(2128).cast()) }
    }
    #[doc = "0x854 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk5(self) -> DIEPEACHMSK5 {
        unsafe { <DIEPEACHMSK5>::from_ptr(self.ptr.wrapping_add(2132).cast()) }
    }
    #[doc = "0x858 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk6(self) -> DIEPEACHMSK6 {
        unsafe { <DIEPEACHMSK6>::from_ptr(self.ptr.wrapping_add(2136).cast()) }
    }
    #[doc = "0x85c - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk7(self) -> DIEPEACHMSK7 {
        unsafe { <DIEPEACHMSK7>::from_ptr(self.ptr.wrapping_add(2140).cast()) }
    }
    #[doc = "0x860 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk8(self) -> DIEPEACHMSK8 {
        unsafe { <DIEPEACHMSK8>::from_ptr(self.ptr.wrapping_add(2144).cast()) }
    }
    #[doc = "0x864 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk9(self) -> DIEPEACHMSK9 {
        unsafe { <DIEPEACHMSK9>::from_ptr(self.ptr.wrapping_add(2148).cast()) }
    }
    #[doc = "0x868 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk10(self) -> DIEPEACHMSK10 {
        unsafe { <DIEPEACHMSK10>::from_ptr(self.ptr.wrapping_add(2152).cast()) }
    }
    #[doc = "0x86c - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk11(self) -> DIEPEACHMSK11 {
        unsafe { <DIEPEACHMSK11>::from_ptr(self.ptr.wrapping_add(2156).cast()) }
    }
    #[doc = "0x870 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk12(self) -> DIEPEACHMSK12 {
        unsafe { <DIEPEACHMSK12>::from_ptr(self.ptr.wrapping_add(2160).cast()) }
    }
    #[doc = "0x874 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk13(self) -> DIEPEACHMSK13 {
        unsafe { <DIEPEACHMSK13>::from_ptr(self.ptr.wrapping_add(2164).cast()) }
    }
    #[doc = "0x878 - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk14(self) -> DIEPEACHMSK14 {
        unsafe { <DIEPEACHMSK14>::from_ptr(self.ptr.wrapping_add(2168).cast()) }
    }
    #[doc = "0x87c - This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepeachmsk15(self) -> DIEPEACHMSK15 {
        unsafe { <DIEPEACHMSK15>::from_ptr(self.ptr.wrapping_add(2172).cast()) }
    }
    #[doc = "0x880 - This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT=1. These registers are endpoint specific mask registers for (DOEPINTn). The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing 0 to the corresponding bit in this register. Status bits are masked by default."]
    #[inline(always)]
    pub const fn doepeachmsk0(self) -> DOEPEACHMSK0 {
        unsafe { <DOEPEACHMSK0>::from_ptr(self.ptr.wrapping_add(2176).cast()) }
    }
    #[doc = "0x884 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk1(self) -> DOEPEACHMSK1 {
        unsafe { <DOEPEACHMSK1>::from_ptr(self.ptr.wrapping_add(2180).cast()) }
    }
    #[doc = "0x888 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk2(self) -> DOEPEACHMSK2 {
        unsafe { <DOEPEACHMSK2>::from_ptr(self.ptr.wrapping_add(2184).cast()) }
    }
    #[doc = "0x88c - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk3(self) -> DOEPEACHMSK3 {
        unsafe { <DOEPEACHMSK3>::from_ptr(self.ptr.wrapping_add(2188).cast()) }
    }
    #[doc = "0x890 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk4(self) -> DOEPEACHMSK4 {
        unsafe { <DOEPEACHMSK4>::from_ptr(self.ptr.wrapping_add(2192).cast()) }
    }
    #[doc = "0x894 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk5(self) -> DOEPEACHMSK5 {
        unsafe { <DOEPEACHMSK5>::from_ptr(self.ptr.wrapping_add(2196).cast()) }
    }
    #[doc = "0x898 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk6(self) -> DOEPEACHMSK6 {
        unsafe { <DOEPEACHMSK6>::from_ptr(self.ptr.wrapping_add(2200).cast()) }
    }
    #[doc = "0x89c - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk7(self) -> DOEPEACHMSK7 {
        unsafe { <DOEPEACHMSK7>::from_ptr(self.ptr.wrapping_add(2204).cast()) }
    }
    #[doc = "0x8a0 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk8(self) -> DOEPEACHMSK8 {
        unsafe { <DOEPEACHMSK8>::from_ptr(self.ptr.wrapping_add(2208).cast()) }
    }
    #[doc = "0x8a4 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk9(self) -> DOEPEACHMSK9 {
        unsafe { <DOEPEACHMSK9>::from_ptr(self.ptr.wrapping_add(2212).cast()) }
    }
    #[doc = "0x8a8 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk10(self) -> DOEPEACHMSK10 {
        unsafe { <DOEPEACHMSK10>::from_ptr(self.ptr.wrapping_add(2216).cast()) }
    }
    #[doc = "0x8ac - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk11(self) -> DOEPEACHMSK11 {
        unsafe { <DOEPEACHMSK11>::from_ptr(self.ptr.wrapping_add(2220).cast()) }
    }
    #[doc = "0x8b0 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk12(self) -> DOEPEACHMSK12 {
        unsafe { <DOEPEACHMSK12>::from_ptr(self.ptr.wrapping_add(2224).cast()) }
    }
    #[doc = "0x8b4 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk13(self) -> DOEPEACHMSK13 {
        unsafe { <DOEPEACHMSK13>::from_ptr(self.ptr.wrapping_add(2228).cast()) }
    }
    #[doc = "0x8b8 - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk14(self) -> DOEPEACHMSK14 {
        unsafe { <DOEPEACHMSK14>::from_ptr(self.ptr.wrapping_add(2232).cast()) }
    }
    #[doc = "0x8bc - This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn doepeachmsk15(self) -> DOEPEACHMSK15 {
        unsafe { <DOEPEACHMSK15>::from_ptr(self.ptr.wrapping_add(2236).cast()) }
    }
    #[doc = "0x900 - This register is used to control the characteristics of the IN Endpoint 0 of the Device controller."]
    #[inline(always)]
    pub const fn diepctl0(self) -> DIEPCTL0 {
        unsafe { <DIEPCTL0>::from_ptr(self.ptr.wrapping_add(2304).cast()) }
    }
    #[doc = "0x908 - This register indicates the status of an endpoint with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the OUT Endpoints Interrupt bit or IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively) is set. Before the application can read this register, it must first read the Device All Endpoints Interrupt (DAINT) register to get the exact endpoint number for the Device Endpoint-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the DAINT and GINTSTS registers"]
    #[inline(always)]
    pub const fn diepint0(self) -> DIEPINT0 {
        unsafe { <DIEPINT0>::from_ptr(self.ptr.wrapping_add(2312).cast()) }
    }
    #[doc = "0x910 - The application must modify this register before enabling endpoint 0. Once endpoint 0 is enabled using Endpoint Enable bit of the Device Control Endpoint 0 Control registers (DIEPCTL0.EPEna/DOEPCTL0.EPEna), the core modifies this register. The application can only read this register once the core has cleared the Endpoint Enable bit. Nonzero endpoints use the registers for endpoints 115. When Scatter/Gather DMA mode is enabled, this register must not be programmed by the application. If the application reads this register when Scatter/Gather DMA mode is enabled, the core returns all zeros."]
    #[inline(always)]
    pub const fn dieptsiz0(self) -> DIEPTSIZ0 {
        unsafe { <DIEPTSIZ0>::from_ptr(self.ptr.wrapping_add(2320).cast()) }
    }
    #[doc = "0x914 - This register contains the DMA Address for the IN Endpoint 0 of the Device controller."]
    #[inline(always)]
    pub const fn diepdma0(self) -> DIEPDMA0 {
        unsafe { <DIEPDMA0>::from_ptr(self.ptr.wrapping_add(2324).cast()) }
    }
    #[doc = "0x918 - This register contains information about the IN Endpoint Transmit FIFO of the Device controller."]
    #[inline(always)]
    pub const fn dtxfsts0(self) -> DTXFSTS0 {
        unsafe { <DTXFSTS0>::from_ptr(self.ptr.wrapping_add(2328).cast()) }
    }
    #[doc = "0x91c - This register contains the DMA Buffer Address for the IN Endpoint 0 of the Device controller."]
    #[inline(always)]
    pub const fn diepdmab0(self) -> DIEPDMAB0 {
        unsafe { <DIEPDMAB0>::from_ptr(self.ptr.wrapping_add(2332).cast()) }
    }
    #[doc = "0x920 - This register is used to control the characteristics of Endpoint 1. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl1(self) -> DIEPCTL1 {
        unsafe { <DIEPCTL1>::from_ptr(self.ptr.wrapping_add(2336).cast()) }
    }
    #[doc = "0x928 - This register contains the interrupts for the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint1(self) -> DIEPINT1 {
        unsafe { <DIEPINT1>::from_ptr(self.ptr.wrapping_add(2344).cast()) }
    }
    #[doc = "0x930 - This register reflects the Transfer Size of the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz1(self) -> DIEPTSIZ1 {
        unsafe { <DIEPTSIZ1>::from_ptr(self.ptr.wrapping_add(2352).cast()) }
    }
    #[doc = "0x934 - This register contains the DMA Address for the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma1(self) -> DIEPDMA1 {
        unsafe { <DIEPDMA1>::from_ptr(self.ptr.wrapping_add(2356).cast()) }
    }
    #[doc = "0x938 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts1(self) -> DTXFSTS1 {
        unsafe { <DTXFSTS1>::from_ptr(self.ptr.wrapping_add(2360).cast()) }
    }
    #[doc = "0x93c - This register contains the DMA Buffer Address of the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab1(self) -> DIEPDMAB1 {
        unsafe { <DIEPDMAB1>::from_ptr(self.ptr.wrapping_add(2364).cast()) }
    }
    #[doc = "0x940 - This register is used to control the characteristics of Endpoint 2. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl2(self) -> DIEPCTL2 {
        unsafe { <DIEPCTL2>::from_ptr(self.ptr.wrapping_add(2368).cast()) }
    }
    #[doc = "0x948 - This register contains the interrupts for the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint2(self) -> DIEPINT2 {
        unsafe { <DIEPINT2>::from_ptr(self.ptr.wrapping_add(2376).cast()) }
    }
    #[doc = "0x950 - This register reflects the Transfer Size of the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz2(self) -> DIEPTSIZ2 {
        unsafe { <DIEPTSIZ2>::from_ptr(self.ptr.wrapping_add(2384).cast()) }
    }
    #[doc = "0x954 - This register contains the DMA Address for the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma2(self) -> DIEPDMA2 {
        unsafe { <DIEPDMA2>::from_ptr(self.ptr.wrapping_add(2388).cast()) }
    }
    #[doc = "0x958 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts2(self) -> DTXFSTS2 {
        unsafe { <DTXFSTS2>::from_ptr(self.ptr.wrapping_add(2392).cast()) }
    }
    #[doc = "0x95c - This register contains the DMA Buffer Address of the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab2(self) -> DIEPDMAB2 {
        unsafe { <DIEPDMAB2>::from_ptr(self.ptr.wrapping_add(2396).cast()) }
    }
    #[doc = "0x960 - This register is used to control the characteristics of Endpoint 3. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl3(self) -> DIEPCTL3 {
        unsafe { <DIEPCTL3>::from_ptr(self.ptr.wrapping_add(2400).cast()) }
    }
    #[doc = "0x968 - This register contains the interrupts for the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint3(self) -> DIEPINT3 {
        unsafe { <DIEPINT3>::from_ptr(self.ptr.wrapping_add(2408).cast()) }
    }
    #[doc = "0x970 - This register reflects the Transfer Size of the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz3(self) -> DIEPTSIZ3 {
        unsafe { <DIEPTSIZ3>::from_ptr(self.ptr.wrapping_add(2416).cast()) }
    }
    #[doc = "0x974 - This register contains the DMA Address for the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma3(self) -> DIEPDMA3 {
        unsafe { <DIEPDMA3>::from_ptr(self.ptr.wrapping_add(2420).cast()) }
    }
    #[doc = "0x978 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts3(self) -> DTXFSTS3 {
        unsafe { <DTXFSTS3>::from_ptr(self.ptr.wrapping_add(2424).cast()) }
    }
    #[doc = "0x97c - This register contains the DMA Buffer Address of the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab3(self) -> DIEPDMAB3 {
        unsafe { <DIEPDMAB3>::from_ptr(self.ptr.wrapping_add(2428).cast()) }
    }
    #[doc = "0x980 - This register is used to control the characteristics of Endpoint 4. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl4(self) -> DIEPCTL4 {
        unsafe { <DIEPCTL4>::from_ptr(self.ptr.wrapping_add(2432).cast()) }
    }
    #[doc = "0x988 - This register contains the interrupts for the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint4(self) -> DIEPINT4 {
        unsafe { <DIEPINT4>::from_ptr(self.ptr.wrapping_add(2440).cast()) }
    }
    #[doc = "0x990 - This register reflects the Transfer Size of the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz4(self) -> DIEPTSIZ4 {
        unsafe { <DIEPTSIZ4>::from_ptr(self.ptr.wrapping_add(2448).cast()) }
    }
    #[doc = "0x994 - This register contains the DMA Address for the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma4(self) -> DIEPDMA4 {
        unsafe { <DIEPDMA4>::from_ptr(self.ptr.wrapping_add(2452).cast()) }
    }
    #[doc = "0x998 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts4(self) -> DTXFSTS4 {
        unsafe { <DTXFSTS4>::from_ptr(self.ptr.wrapping_add(2456).cast()) }
    }
    #[doc = "0x99c - This register contains the DMA Buffer Address of the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab4(self) -> DIEPDMAB4 {
        unsafe { <DIEPDMAB4>::from_ptr(self.ptr.wrapping_add(2460).cast()) }
    }
    #[doc = "0x9a0 - This register is used to control the characteristics of Endpoint 5. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl5(self) -> DIEPCTL5 {
        unsafe { <DIEPCTL5>::from_ptr(self.ptr.wrapping_add(2464).cast()) }
    }
    #[doc = "0x9a8 - This register contains the interrupts for the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint5(self) -> DIEPINT5 {
        unsafe { <DIEPINT5>::from_ptr(self.ptr.wrapping_add(2472).cast()) }
    }
    #[doc = "0x9b0 - This register reflects the Transfer Size of the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz5(self) -> DIEPTSIZ5 {
        unsafe { <DIEPTSIZ5>::from_ptr(self.ptr.wrapping_add(2480).cast()) }
    }
    #[doc = "0x9b4 - This register contains the DMA Address for the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma5(self) -> DIEPDMA5 {
        unsafe { <DIEPDMA5>::from_ptr(self.ptr.wrapping_add(2484).cast()) }
    }
    #[doc = "0x9b8 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts5(self) -> DTXFSTS5 {
        unsafe { <DTXFSTS5>::from_ptr(self.ptr.wrapping_add(2488).cast()) }
    }
    #[doc = "0x9bc - This register contains the DMA Buffer Address of the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab5(self) -> DIEPDMAB5 {
        unsafe { <DIEPDMAB5>::from_ptr(self.ptr.wrapping_add(2492).cast()) }
    }
    #[doc = "0x9c0 - This register is used to control the characteristics of Endpoint 6. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl6(self) -> DIEPCTL6 {
        unsafe { <DIEPCTL6>::from_ptr(self.ptr.wrapping_add(2496).cast()) }
    }
    #[doc = "0x9c8 - This register contains the interrupts for the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint6(self) -> DIEPINT6 {
        unsafe { <DIEPINT6>::from_ptr(self.ptr.wrapping_add(2504).cast()) }
    }
    #[doc = "0x9d0 - This register reflects the Transfer Size of the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz6(self) -> DIEPTSIZ6 {
        unsafe { <DIEPTSIZ6>::from_ptr(self.ptr.wrapping_add(2512).cast()) }
    }
    #[doc = "0x9d4 - This register contains the DMA Address for the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma6(self) -> DIEPDMA6 {
        unsafe { <DIEPDMA6>::from_ptr(self.ptr.wrapping_add(2516).cast()) }
    }
    #[doc = "0x9d8 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts6(self) -> DTXFSTS6 {
        unsafe { <DTXFSTS6>::from_ptr(self.ptr.wrapping_add(2520).cast()) }
    }
    #[doc = "0x9dc - This register contains the DMA Buffer Address of the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab6(self) -> DIEPDMAB6 {
        unsafe { <DIEPDMAB6>::from_ptr(self.ptr.wrapping_add(2524).cast()) }
    }
    #[doc = "0x9e0 - This register is used to control the characteristics of Endpoint 7. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl7(self) -> DIEPCTL7 {
        unsafe { <DIEPCTL7>::from_ptr(self.ptr.wrapping_add(2528).cast()) }
    }
    #[doc = "0x9e8 - This register contains the interrupts for the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint7(self) -> DIEPINT7 {
        unsafe { <DIEPINT7>::from_ptr(self.ptr.wrapping_add(2536).cast()) }
    }
    #[doc = "0x9f0 - This register reflects the Transfer Size of the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz7(self) -> DIEPTSIZ7 {
        unsafe { <DIEPTSIZ7>::from_ptr(self.ptr.wrapping_add(2544).cast()) }
    }
    #[doc = "0x9f4 - This register contains the DMA Address for the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma7(self) -> DIEPDMA7 {
        unsafe { <DIEPDMA7>::from_ptr(self.ptr.wrapping_add(2548).cast()) }
    }
    #[doc = "0x9f8 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts7(self) -> DTXFSTS7 {
        unsafe { <DTXFSTS7>::from_ptr(self.ptr.wrapping_add(2552).cast()) }
    }
    #[doc = "0x9fc - This register contains the DMA Buffer Address of the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab7(self) -> DIEPDMAB7 {
        unsafe { <DIEPDMAB7>::from_ptr(self.ptr.wrapping_add(2556).cast()) }
    }
    #[doc = "0xa00 - This register is used to control the characteristics of Endpoint 8. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl8(self) -> DIEPCTL8 {
        unsafe { <DIEPCTL8>::from_ptr(self.ptr.wrapping_add(2560).cast()) }
    }
    #[doc = "0xa08 - This register contains the interrupts for the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint8(self) -> DIEPINT8 {
        unsafe { <DIEPINT8>::from_ptr(self.ptr.wrapping_add(2568).cast()) }
    }
    #[doc = "0xa10 - This register reflects the Transfer Size of the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz8(self) -> DIEPTSIZ8 {
        unsafe { <DIEPTSIZ8>::from_ptr(self.ptr.wrapping_add(2576).cast()) }
    }
    #[doc = "0xa14 - This register contains the DMA Address for the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma8(self) -> DIEPDMA8 {
        unsafe { <DIEPDMA8>::from_ptr(self.ptr.wrapping_add(2580).cast()) }
    }
    #[doc = "0xa18 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts8(self) -> DTXFSTS8 {
        unsafe { <DTXFSTS8>::from_ptr(self.ptr.wrapping_add(2584).cast()) }
    }
    #[doc = "0xa1c - This register contains the DMA Buffer Address of the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab8(self) -> DIEPDMAB8 {
        unsafe { <DIEPDMAB8>::from_ptr(self.ptr.wrapping_add(2588).cast()) }
    }
    #[doc = "0xa20 - This register is used to control the characteristics of Endpoint 9. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl9(self) -> DIEPCTL9 {
        unsafe { <DIEPCTL9>::from_ptr(self.ptr.wrapping_add(2592).cast()) }
    }
    #[doc = "0xa28 - This register contains the interrupts for the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint9(self) -> DIEPINT9 {
        unsafe { <DIEPINT9>::from_ptr(self.ptr.wrapping_add(2600).cast()) }
    }
    #[doc = "0xa30 - This register reflects the Transfer Size of the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz9(self) -> DIEPTSIZ9 {
        unsafe { <DIEPTSIZ9>::from_ptr(self.ptr.wrapping_add(2608).cast()) }
    }
    #[doc = "0xa34 - This register contains the DMA Address for the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma9(self) -> DIEPDMA9 {
        unsafe { <DIEPDMA9>::from_ptr(self.ptr.wrapping_add(2612).cast()) }
    }
    #[doc = "0xa38 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts9(self) -> DTXFSTS9 {
        unsafe { <DTXFSTS9>::from_ptr(self.ptr.wrapping_add(2616).cast()) }
    }
    #[doc = "0xa3c - This register contains the DMA Buffer Address of the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab9(self) -> DIEPDMAB9 {
        unsafe { <DIEPDMAB9>::from_ptr(self.ptr.wrapping_add(2620).cast()) }
    }
    #[doc = "0xa40 - This register is used to control the characteristics of Endpoint 10. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl10(self) -> DIEPCTL10 {
        unsafe { <DIEPCTL10>::from_ptr(self.ptr.wrapping_add(2624).cast()) }
    }
    #[doc = "0xa48 - This register contains the interrupts for the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint10(self) -> DIEPINT10 {
        unsafe { <DIEPINT10>::from_ptr(self.ptr.wrapping_add(2632).cast()) }
    }
    #[doc = "0xa50 - This register reflects the Transfer Size of the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz10(self) -> DIEPTSIZ10 {
        unsafe { <DIEPTSIZ10>::from_ptr(self.ptr.wrapping_add(2640).cast()) }
    }
    #[doc = "0xa54 - This register contains the DMA Address for the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma10(self) -> DIEPDMA10 {
        unsafe { <DIEPDMA10>::from_ptr(self.ptr.wrapping_add(2644).cast()) }
    }
    #[doc = "0xa58 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts10(self) -> DTXFSTS10 {
        unsafe { <DTXFSTS10>::from_ptr(self.ptr.wrapping_add(2648).cast()) }
    }
    #[doc = "0xa5c - This register contains the DMA Buffer Address of the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab10(self) -> DIEPDMAB10 {
        unsafe { <DIEPDMAB10>::from_ptr(self.ptr.wrapping_add(2652).cast()) }
    }
    #[doc = "0xa60 - This register is used to control the characteristics of Endpoint 11. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl11(self) -> DIEPCTL11 {
        unsafe { <DIEPCTL11>::from_ptr(self.ptr.wrapping_add(2656).cast()) }
    }
    #[doc = "0xa68 - This register contains the interrupts for the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint11(self) -> DIEPINT11 {
        unsafe { <DIEPINT11>::from_ptr(self.ptr.wrapping_add(2664).cast()) }
    }
    #[doc = "0xa70 - This register reflects the Transfer Size of the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz11(self) -> DIEPTSIZ11 {
        unsafe { <DIEPTSIZ11>::from_ptr(self.ptr.wrapping_add(2672).cast()) }
    }
    #[doc = "0xa74 - This register contains the DMA Address for the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma11(self) -> DIEPDMA11 {
        unsafe { <DIEPDMA11>::from_ptr(self.ptr.wrapping_add(2676).cast()) }
    }
    #[doc = "0xa78 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts11(self) -> DTXFSTS11 {
        unsafe { <DTXFSTS11>::from_ptr(self.ptr.wrapping_add(2680).cast()) }
    }
    #[doc = "0xa7c - This register contains the DMA Buffer Address of the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab11(self) -> DIEPDMAB11 {
        unsafe { <DIEPDMAB11>::from_ptr(self.ptr.wrapping_add(2684).cast()) }
    }
    #[doc = "0xa80 - This register is used to control the characteristics of Endpoint 12. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl12(self) -> DIEPCTL12 {
        unsafe { <DIEPCTL12>::from_ptr(self.ptr.wrapping_add(2688).cast()) }
    }
    #[doc = "0xa88 - This register contains the interrupts for the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint12(self) -> DIEPINT12 {
        unsafe { <DIEPINT12>::from_ptr(self.ptr.wrapping_add(2696).cast()) }
    }
    #[doc = "0xa90 - This register reflects the Transfer Size of the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz12(self) -> DIEPTSIZ12 {
        unsafe { <DIEPTSIZ12>::from_ptr(self.ptr.wrapping_add(2704).cast()) }
    }
    #[doc = "0xa94 - This register contains the DMA Address for the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma12(self) -> DIEPDMA12 {
        unsafe { <DIEPDMA12>::from_ptr(self.ptr.wrapping_add(2708).cast()) }
    }
    #[doc = "0xa98 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts12(self) -> DTXFSTS12 {
        unsafe { <DTXFSTS12>::from_ptr(self.ptr.wrapping_add(2712).cast()) }
    }
    #[doc = "0xa9c - This register contains the DMA Buffer Address of the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab12(self) -> DIEPDMAB12 {
        unsafe { <DIEPDMAB12>::from_ptr(self.ptr.wrapping_add(2716).cast()) }
    }
    #[doc = "0xaa0 - This register is used to control the characteristics of Endpoint 13. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl13(self) -> DIEPCTL13 {
        unsafe { <DIEPCTL13>::from_ptr(self.ptr.wrapping_add(2720).cast()) }
    }
    #[doc = "0xaa8 - This register contains the interrupts for the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint13(self) -> DIEPINT13 {
        unsafe { <DIEPINT13>::from_ptr(self.ptr.wrapping_add(2728).cast()) }
    }
    #[doc = "0xab0 - This register reflects the Transfer Size of the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz13(self) -> DIEPTSIZ13 {
        unsafe { <DIEPTSIZ13>::from_ptr(self.ptr.wrapping_add(2736).cast()) }
    }
    #[doc = "0xab4 - This register contains the DMA Address for the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma13(self) -> DIEPDMA13 {
        unsafe { <DIEPDMA13>::from_ptr(self.ptr.wrapping_add(2740).cast()) }
    }
    #[doc = "0xab8 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts13(self) -> DTXFSTS13 {
        unsafe { <DTXFSTS13>::from_ptr(self.ptr.wrapping_add(2744).cast()) }
    }
    #[doc = "0xabc - This register contains the DMA Buffer Address of the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab13(self) -> DIEPDMAB13 {
        unsafe { <DIEPDMAB13>::from_ptr(self.ptr.wrapping_add(2748).cast()) }
    }
    #[doc = "0xac0 - This register is used to control the characteristics of Endpoint 14. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl14(self) -> DIEPCTL14 {
        unsafe { <DIEPCTL14>::from_ptr(self.ptr.wrapping_add(2752).cast()) }
    }
    #[doc = "0xac8 - This register contains the interrupts for the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint14(self) -> DIEPINT14 {
        unsafe { <DIEPINT14>::from_ptr(self.ptr.wrapping_add(2760).cast()) }
    }
    #[doc = "0xad0 - This register reflects the Transfer Size of the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz14(self) -> DIEPTSIZ14 {
        unsafe { <DIEPTSIZ14>::from_ptr(self.ptr.wrapping_add(2768).cast()) }
    }
    #[doc = "0xad4 - This register contains the DMA Address for the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma14(self) -> DIEPDMA14 {
        unsafe { <DIEPDMA14>::from_ptr(self.ptr.wrapping_add(2772).cast()) }
    }
    #[doc = "0xad8 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts14(self) -> DTXFSTS14 {
        unsafe { <DTXFSTS14>::from_ptr(self.ptr.wrapping_add(2776).cast()) }
    }
    #[doc = "0xadc - This register contains the DMA Buffer Address of the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab14(self) -> DIEPDMAB14 {
        unsafe { <DIEPDMAB14>::from_ptr(self.ptr.wrapping_add(2780).cast()) }
    }
    #[doc = "0xae0 - This register is used to control the characteristics of Endpoint 15. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl15(self) -> DIEPCTL15 {
        unsafe { <DIEPCTL15>::from_ptr(self.ptr.wrapping_add(2784).cast()) }
    }
    #[doc = "0xae8 - This register contains the interrupts for the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint15(self) -> DIEPINT15 {
        unsafe { <DIEPINT15>::from_ptr(self.ptr.wrapping_add(2792).cast()) }
    }
    #[doc = "0xaf0 - This register reflects the Transfer Size of the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz15(self) -> DIEPTSIZ15 {
        unsafe { <DIEPTSIZ15>::from_ptr(self.ptr.wrapping_add(2800).cast()) }
    }
    #[doc = "0xaf4 - This register contains the DMA Address for the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma15(self) -> DIEPDMA15 {
        unsafe { <DIEPDMA15>::from_ptr(self.ptr.wrapping_add(2804).cast()) }
    }
    #[doc = "0xaf8 - This register reflects the status of the IN Endpoint Transmit FIFO Status Register 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts15(self) -> DTXFSTS15 {
        unsafe { <DTXFSTS15>::from_ptr(self.ptr.wrapping_add(2808).cast()) }
    }
    #[doc = "0xafc - This register contains the DMA Buffer Address of the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab15(self) -> DIEPDMAB15 {
        unsafe { <DIEPDMAB15>::from_ptr(self.ptr.wrapping_add(2812).cast()) }
    }
    #[doc = "0xb00 - This register is used to control the characteristics of the OUT Endpoint 0 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl0(self) -> DOEPCTL0 {
        unsafe { <DOEPCTL0>::from_ptr(self.ptr.wrapping_add(2816).cast()) }
    }
    #[doc = "0xb08 - This register contains the interrupts for the OUT Endpoint 0 of the Device controller."]
    #[inline(always)]
    pub const fn doepint0(self) -> DOEPINT0 {
        unsafe { <DOEPINT0>::from_ptr(self.ptr.wrapping_add(2824).cast()) }
    }
    #[doc = "0xb10 - This register contains the Transfer Size for the OUT Endpoint 0 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz0(self) -> DOEPTSIZ0 {
        unsafe { <DOEPTSIZ0>::from_ptr(self.ptr.wrapping_add(2832).cast()) }
    }
    #[doc = "0xb14 - This register contains the DMA Address for the OUT Endpoint 0 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma0(self) -> DOEPDMA0 {
        unsafe { <DOEPDMA0>::from_ptr(self.ptr.wrapping_add(2836).cast()) }
    }
    #[doc = "0xb1c - This register contains the DMA Buffer Address for the OUT Endpoint 0 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab0(self) -> DOEPDMAB0 {
        unsafe { <DOEPDMAB0>::from_ptr(self.ptr.wrapping_add(2844).cast()) }
    }
    #[doc = "0xb20 - This register is used to control the characteristics of OUT Endpoint 1 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl1(self) -> DOEPCTL1 {
        unsafe { <DOEPCTL1>::from_ptr(self.ptr.wrapping_add(2848).cast()) }
    }
    #[doc = "0xb28 - This register contains the interrupts for the OUT Endpoint 1 of the Device controller."]
    #[inline(always)]
    pub const fn doepint1(self) -> DOEPINT1 {
        unsafe { <DOEPINT1>::from_ptr(self.ptr.wrapping_add(2856).cast()) }
    }
    #[doc = "0xb30 - This register contains the Transfer Size for the OUT Endpoint 1 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz1(self) -> DOEPTSIZ1 {
        unsafe { <DOEPTSIZ1>::from_ptr(self.ptr.wrapping_add(2864).cast()) }
    }
    #[doc = "0xb34 - This register contains the DMA Address for the OUT Endpoint 1 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma1(self) -> DOEPDMA1 {
        unsafe { <DOEPDMA1>::from_ptr(self.ptr.wrapping_add(2868).cast()) }
    }
    #[doc = "0xb3c - This register contains the DMA Buffer Address for the OUT Endpoint 1 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab1(self) -> DOEPDMAB1 {
        unsafe { <DOEPDMAB1>::from_ptr(self.ptr.wrapping_add(2876).cast()) }
    }
    #[doc = "0xb40 - This register is used to control the characteristics of OUT Endpoint 2 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl2(self) -> DOEPCTL2 {
        unsafe { <DOEPCTL2>::from_ptr(self.ptr.wrapping_add(2880).cast()) }
    }
    #[doc = "0xb48 - This register contains the interrupts for the OUT Endpoint 2 of the Device controller."]
    #[inline(always)]
    pub const fn doepint2(self) -> DOEPINT2 {
        unsafe { <DOEPINT2>::from_ptr(self.ptr.wrapping_add(2888).cast()) }
    }
    #[doc = "0xb50 - This register contains the Transfer Size for the OUT Endpoint 2 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz2(self) -> DOEPTSIZ2 {
        unsafe { <DOEPTSIZ2>::from_ptr(self.ptr.wrapping_add(2896).cast()) }
    }
    #[doc = "0xb54 - This register contains the DMA Address for the OUT Endpoint 2 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma2(self) -> DOEPDMA2 {
        unsafe { <DOEPDMA2>::from_ptr(self.ptr.wrapping_add(2900).cast()) }
    }
    #[doc = "0xb5c - This register contains the DMA Buffer Address for the OUT Endpoint 2 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab2(self) -> DOEPDMAB2 {
        unsafe { <DOEPDMAB2>::from_ptr(self.ptr.wrapping_add(2908).cast()) }
    }
    #[doc = "0xb60 - This register is used to control the characteristics of OUT Endpoint 3 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl3(self) -> DOEPCTL3 {
        unsafe { <DOEPCTL3>::from_ptr(self.ptr.wrapping_add(2912).cast()) }
    }
    #[doc = "0xb68 - This register contains the interrupts for the OUT Endpoint 3 of the Device controller."]
    #[inline(always)]
    pub const fn doepint3(self) -> DOEPINT3 {
        unsafe { <DOEPINT3>::from_ptr(self.ptr.wrapping_add(2920).cast()) }
    }
    #[doc = "0xb70 - This register contains the Transfer Size for the OUT Endpoint 3 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz3(self) -> DOEPTSIZ3 {
        unsafe { <DOEPTSIZ3>::from_ptr(self.ptr.wrapping_add(2928).cast()) }
    }
    #[doc = "0xb74 - This register contains the DMA Address for the OUT Endpoint 3 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma3(self) -> DOEPDMA3 {
        unsafe { <DOEPDMA3>::from_ptr(self.ptr.wrapping_add(2932).cast()) }
    }
    #[doc = "0xb7c - This register contains the DMA Buffer Address for the OUT Endpoint 3 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab3(self) -> DOEPDMAB3 {
        unsafe { <DOEPDMAB3>::from_ptr(self.ptr.wrapping_add(2940).cast()) }
    }
    #[doc = "0xb80 - This register is used to control the characteristics of OUT Endpoint 4 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl4(self) -> DOEPCTL4 {
        unsafe { <DOEPCTL4>::from_ptr(self.ptr.wrapping_add(2944).cast()) }
    }
    #[doc = "0xb88 - This register contains the interrupts for the OUT Endpoint 4 of the Device controller."]
    #[inline(always)]
    pub const fn doepint4(self) -> DOEPINT4 {
        unsafe { <DOEPINT4>::from_ptr(self.ptr.wrapping_add(2952).cast()) }
    }
    #[doc = "0xb90 - This register contains the Transfer Size for the OUT Endpoint 4 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz4(self) -> DOEPTSIZ4 {
        unsafe { <DOEPTSIZ4>::from_ptr(self.ptr.wrapping_add(2960).cast()) }
    }
    #[doc = "0xb94 - This register contains the DMA Address for the OUT Endpoint 4 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma4(self) -> DOEPDMA4 {
        unsafe { <DOEPDMA4>::from_ptr(self.ptr.wrapping_add(2964).cast()) }
    }
    #[doc = "0xb9c - This register contains the DMA Buffer Address for the OUT Endpoint 4 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab4(self) -> DOEPDMAB4 {
        unsafe { <DOEPDMAB4>::from_ptr(self.ptr.wrapping_add(2972).cast()) }
    }
    #[doc = "0xba0 - This register is used to control the characteristics of OUT Endpoint 5 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl5(self) -> DOEPCTL5 {
        unsafe { <DOEPCTL5>::from_ptr(self.ptr.wrapping_add(2976).cast()) }
    }
    #[doc = "0xba8 - This register contains the interrupts for the OUT Endpoint 5 of the Device controller."]
    #[inline(always)]
    pub const fn doepint5(self) -> DOEPINT5 {
        unsafe { <DOEPINT5>::from_ptr(self.ptr.wrapping_add(2984).cast()) }
    }
    #[doc = "0xbb0 - This register contains the Transfer Size for the OUT Endpoint 5 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz5(self) -> DOEPTSIZ5 {
        unsafe { <DOEPTSIZ5>::from_ptr(self.ptr.wrapping_add(2992).cast()) }
    }
    #[doc = "0xbb4 - This register contains the DMA Address for the OUT Endpoint 5 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma5(self) -> DOEPDMA5 {
        unsafe { <DOEPDMA5>::from_ptr(self.ptr.wrapping_add(2996).cast()) }
    }
    #[doc = "0xbbc - This register contains the DMA Buffer Address for the OUT Endpoint 5 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab5(self) -> DOEPDMAB5 {
        unsafe { <DOEPDMAB5>::from_ptr(self.ptr.wrapping_add(3004).cast()) }
    }
    #[doc = "0xbc0 - This register is used to control the characteristics of OUT Endpoint 6 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl6(self) -> DOEPCTL6 {
        unsafe { <DOEPCTL6>::from_ptr(self.ptr.wrapping_add(3008).cast()) }
    }
    #[doc = "0xbc8 - This register contains the interrupts for the OUT Endpoint 6 of the Device controller."]
    #[inline(always)]
    pub const fn doepint6(self) -> DOEPINT6 {
        unsafe { <DOEPINT6>::from_ptr(self.ptr.wrapping_add(3016).cast()) }
    }
    #[doc = "0xbd0 - This register contains the Transfer Size for the OUT Endpoint 6 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz6(self) -> DOEPTSIZ6 {
        unsafe { <DOEPTSIZ6>::from_ptr(self.ptr.wrapping_add(3024).cast()) }
    }
    #[doc = "0xbd4 - This register contains the DMA Address for the OUT Endpoint 6 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma6(self) -> DOEPDMA6 {
        unsafe { <DOEPDMA6>::from_ptr(self.ptr.wrapping_add(3028).cast()) }
    }
    #[doc = "0xbdc - This register contains the DMA Buffer Address for the OUT Endpoint 6 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab6(self) -> DOEPDMAB6 {
        unsafe { <DOEPDMAB6>::from_ptr(self.ptr.wrapping_add(3036).cast()) }
    }
    #[doc = "0xbe0 - This register is used to control the characteristics of OUT Endpoint 7 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl7(self) -> DOEPCTL7 {
        unsafe { <DOEPCTL7>::from_ptr(self.ptr.wrapping_add(3040).cast()) }
    }
    #[doc = "0xbe8 - This register contains the interrupts for the OUT Endpoint 7 of the Device controller."]
    #[inline(always)]
    pub const fn doepint7(self) -> DOEPINT7 {
        unsafe { <DOEPINT7>::from_ptr(self.ptr.wrapping_add(3048).cast()) }
    }
    #[doc = "0xbf0 - This register contains the Transfer Size for the OUT Endpoint 7 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz7(self) -> DOEPTSIZ7 {
        unsafe { <DOEPTSIZ7>::from_ptr(self.ptr.wrapping_add(3056).cast()) }
    }
    #[doc = "0xbf4 - This register contains the DMA Address for the OUT Endpoint 7 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma7(self) -> DOEPDMA7 {
        unsafe { <DOEPDMA7>::from_ptr(self.ptr.wrapping_add(3060).cast()) }
    }
    #[doc = "0xbfc - This register contains the DMA Buffer Address for the OUT Endpoint 7 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab7(self) -> DOEPDMAB7 {
        unsafe { <DOEPDMAB7>::from_ptr(self.ptr.wrapping_add(3068).cast()) }
    }
    #[doc = "0xc00 - This register is used to control the characteristics of OUT Endpoint 8 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl8(self) -> DOEPCTL8 {
        unsafe { <DOEPCTL8>::from_ptr(self.ptr.wrapping_add(3072).cast()) }
    }
    #[doc = "0xc08 - This register contains the interrupts for the OUT Endpoint 8 of the Device controller."]
    #[inline(always)]
    pub const fn doepint8(self) -> DOEPINT8 {
        unsafe { <DOEPINT8>::from_ptr(self.ptr.wrapping_add(3080).cast()) }
    }
    #[doc = "0xc10 - This register contains the Transfer Size for the OUT Endpoint 8 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz8(self) -> DOEPTSIZ8 {
        unsafe { <DOEPTSIZ8>::from_ptr(self.ptr.wrapping_add(3088).cast()) }
    }
    #[doc = "0xc14 - This register contains the DMA Address for the OUT Endpoint 8 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma8(self) -> DOEPDMA8 {
        unsafe { <DOEPDMA8>::from_ptr(self.ptr.wrapping_add(3092).cast()) }
    }
    #[doc = "0xc1c - This register contains the DMA Buffer Address for the OUT Endpoint 8 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab8(self) -> DOEPDMAB8 {
        unsafe { <DOEPDMAB8>::from_ptr(self.ptr.wrapping_add(3100).cast()) }
    }
    #[doc = "0xc20 - This register is used to control the characteristics of OUT Endpoint 9 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl9(self) -> DOEPCTL9 {
        unsafe { <DOEPCTL9>::from_ptr(self.ptr.wrapping_add(3104).cast()) }
    }
    #[doc = "0xc28 - This register contains the interrupts for the OUT Endpoint 9 of the Device controller."]
    #[inline(always)]
    pub const fn doepint9(self) -> DOEPINT9 {
        unsafe { <DOEPINT9>::from_ptr(self.ptr.wrapping_add(3112).cast()) }
    }
    #[doc = "0xc30 - This register contains the Transfer Size for the OUT Endpoint 9 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz9(self) -> DOEPTSIZ9 {
        unsafe { <DOEPTSIZ9>::from_ptr(self.ptr.wrapping_add(3120).cast()) }
    }
    #[doc = "0xc34 - This register contains the DMA Address for the OUT Endpoint 9 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma9(self) -> DOEPDMA9 {
        unsafe { <DOEPDMA9>::from_ptr(self.ptr.wrapping_add(3124).cast()) }
    }
    #[doc = "0xc3c - This register contains the DMA Buffer Address for the OUT Endpoint 9 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab9(self) -> DOEPDMAB9 {
        unsafe { <DOEPDMAB9>::from_ptr(self.ptr.wrapping_add(3132).cast()) }
    }
    #[doc = "0xc40 - This register is used to control the characteristics of OUT Endpoint 10 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl10(self) -> DOEPCTL10 {
        unsafe { <DOEPCTL10>::from_ptr(self.ptr.wrapping_add(3136).cast()) }
    }
    #[doc = "0xc48 - This register contains the interrupts for the OUT Endpoint 10 of the Device controller."]
    #[inline(always)]
    pub const fn doepint10(self) -> DOEPINT10 {
        unsafe { <DOEPINT10>::from_ptr(self.ptr.wrapping_add(3144).cast()) }
    }
    #[doc = "0xc50 - This register contains the Transfer Size for the OUT Endpoint 10 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz10(self) -> DOEPTSIZ10 {
        unsafe { <DOEPTSIZ10>::from_ptr(self.ptr.wrapping_add(3152).cast()) }
    }
    #[doc = "0xc54 - This register contains the DMA Address for the OUT Endpoint 10 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma10(self) -> DOEPDMA10 {
        unsafe { <DOEPDMA10>::from_ptr(self.ptr.wrapping_add(3156).cast()) }
    }
    #[doc = "0xc5c - This register contains the DMA Buffer Address for the OUT Endpoint 10 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab10(self) -> DOEPDMAB10 {
        unsafe { <DOEPDMAB10>::from_ptr(self.ptr.wrapping_add(3164).cast()) }
    }
    #[doc = "0xc60 - This register is used to control the characteristics of OUT Endpoint 11 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl11(self) -> DOEPCTL11 {
        unsafe { <DOEPCTL11>::from_ptr(self.ptr.wrapping_add(3168).cast()) }
    }
    #[doc = "0xc68 - This register contains the interrupts for the OUT Endpoint 11 of the Device controller."]
    #[inline(always)]
    pub const fn doepint11(self) -> DOEPINT11 {
        unsafe { <DOEPINT11>::from_ptr(self.ptr.wrapping_add(3176).cast()) }
    }
    #[doc = "0xc70 - This register contains the Transfer Size for the OUT Endpoint 11 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz11(self) -> DOEPTSIZ11 {
        unsafe { <DOEPTSIZ11>::from_ptr(self.ptr.wrapping_add(3184).cast()) }
    }
    #[doc = "0xc74 - This register contains the DMA Address for the OUT Endpoint 11 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma11(self) -> DOEPDMA11 {
        unsafe { <DOEPDMA11>::from_ptr(self.ptr.wrapping_add(3188).cast()) }
    }
    #[doc = "0xc7c - This register contains the DMA Buffer Address for the OUT Endpoint 11 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab11(self) -> DOEPDMAB11 {
        unsafe { <DOEPDMAB11>::from_ptr(self.ptr.wrapping_add(3196).cast()) }
    }
    #[doc = "0xc80 - This register is used to control the characteristics of OUT Endpoint 12 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl12(self) -> DOEPCTL12 {
        unsafe { <DOEPCTL12>::from_ptr(self.ptr.wrapping_add(3200).cast()) }
    }
    #[doc = "0xc88 - This register contains the interrupts for the OUT Endpoint 12 of the Device controller."]
    #[inline(always)]
    pub const fn doepint12(self) -> DOEPINT12 {
        unsafe { <DOEPINT12>::from_ptr(self.ptr.wrapping_add(3208).cast()) }
    }
    #[doc = "0xc90 - This register contains the Transfer Size for the OUT Endpoint 12 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz12(self) -> DOEPTSIZ12 {
        unsafe { <DOEPTSIZ12>::from_ptr(self.ptr.wrapping_add(3216).cast()) }
    }
    #[doc = "0xc94 - This register contains the DMA Address for the OUT Endpoint 12 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma12(self) -> DOEPDMA12 {
        unsafe { <DOEPDMA12>::from_ptr(self.ptr.wrapping_add(3220).cast()) }
    }
    #[doc = "0xc9c - This register contains the DMA Buffer Address for the OUT Endpoint 12 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab12(self) -> DOEPDMAB12 {
        unsafe { <DOEPDMAB12>::from_ptr(self.ptr.wrapping_add(3228).cast()) }
    }
    #[doc = "0xca0 - This register is used to control the characteristics of OUT Endpoint 13 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl13(self) -> DOEPCTL13 {
        unsafe { <DOEPCTL13>::from_ptr(self.ptr.wrapping_add(3232).cast()) }
    }
    #[doc = "0xca8 - This register contains the interrupts for the OUT Endpoint 13 of the Device controller."]
    #[inline(always)]
    pub const fn doepint13(self) -> DOEPINT13 {
        unsafe { <DOEPINT13>::from_ptr(self.ptr.wrapping_add(3240).cast()) }
    }
    #[doc = "0xcb0 - This register contains the Transfer Size for the OUT Endpoint 13 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz13(self) -> DOEPTSIZ13 {
        unsafe { <DOEPTSIZ13>::from_ptr(self.ptr.wrapping_add(3248).cast()) }
    }
    #[doc = "0xcb4 - This register contains the DMA Address for the OUT Endpoint 13 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma13(self) -> DOEPDMA13 {
        unsafe { <DOEPDMA13>::from_ptr(self.ptr.wrapping_add(3252).cast()) }
    }
    #[doc = "0xcbc - This register contains the DMA Buffer Address for the OUT Endpoint 13 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab13(self) -> DOEPDMAB13 {
        unsafe { <DOEPDMAB13>::from_ptr(self.ptr.wrapping_add(3260).cast()) }
    }
    #[doc = "0xcc0 - This register is used to control the characteristics of OUT Endpoint 14 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl14(self) -> DOEPCTL14 {
        unsafe { <DOEPCTL14>::from_ptr(self.ptr.wrapping_add(3264).cast()) }
    }
    #[doc = "0xcc8 - This register contains the interrupts for the OUT Endpoint 14 of the Device controller."]
    #[inline(always)]
    pub const fn doepint14(self) -> DOEPINT14 {
        unsafe { <DOEPINT14>::from_ptr(self.ptr.wrapping_add(3272).cast()) }
    }
    #[doc = "0xcd0 - This register contains the Transfer Size for the OUT Endpoint 14 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz14(self) -> DOEPTSIZ14 {
        unsafe { <DOEPTSIZ14>::from_ptr(self.ptr.wrapping_add(3280).cast()) }
    }
    #[doc = "0xcd4 - This register contains the DMA Address for the OUT Endpoint 14 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma14(self) -> DOEPDMA14 {
        unsafe { <DOEPDMA14>::from_ptr(self.ptr.wrapping_add(3284).cast()) }
    }
    #[doc = "0xcdc - This register contains the DMA Buffer Address for the OUT Endpoint 14 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab14(self) -> DOEPDMAB14 {
        unsafe { <DOEPDMAB14>::from_ptr(self.ptr.wrapping_add(3292).cast()) }
    }
    #[doc = "0xce0 - This register is used to control the characteristics of OUT Endpoint 15 of the Device controller."]
    #[inline(always)]
    pub const fn doepctl15(self) -> DOEPCTL15 {
        unsafe { <DOEPCTL15>::from_ptr(self.ptr.wrapping_add(3296).cast()) }
    }
    #[doc = "0xce8 - This register contains the interrupts for the OUT Endpoint 15 of the Device controller."]
    #[inline(always)]
    pub const fn doepint15(self) -> DOEPINT15 {
        unsafe { <DOEPINT15>::from_ptr(self.ptr.wrapping_add(3304).cast()) }
    }
    #[doc = "0xcf0 - This register contains the Transfer Size for the OUT Endpoint 15 of the Device controller."]
    #[inline(always)]
    pub const fn doeptsiz15(self) -> DOEPTSIZ15 {
        unsafe { <DOEPTSIZ15>::from_ptr(self.ptr.wrapping_add(3312).cast()) }
    }
    #[doc = "0xcf4 - This register contains the DMA Address for the OUT Endpoint 15 of the Device controller."]
    #[inline(always)]
    pub const fn doepdma15(self) -> DOEPDMA15 {
        unsafe { <DOEPDMA15>::from_ptr(self.ptr.wrapping_add(3316).cast()) }
    }
    #[doc = "0xcfc - This register contains the DMA Buffer Address for the OUT Endpoint 15 of the Device controller."]
    #[inline(always)]
    pub const fn doepdmab15(self) -> DOEPDMAB15 {
        unsafe { <DOEPDMAB15>::from_ptr(self.ptr.wrapping_add(3324).cast()) }
    }
    #[doc = "0xe00 - This register is used to control the Power and Clock Gating characteristics of the controller."]
    #[inline(always)]
    pub const fn pcgcctl(self) -> PCGCCTL {
        unsafe { <PCGCCTL>::from_ptr(self.ptr.wrapping_add(3584).cast()) }
    }
    #[doc = "0xf00 - This register is used to disable STAR fixes added in the controller. The application can set the register fields to operate with the functionality before the fix was done."]
    #[inline(always)]
    pub const fn gstarfxdis(self) -> GSTARFXDIS {
        unsafe { <GSTARFXDIS>::from_ptr(self.ptr.wrapping_add(3840).cast()) }
    }
}
#[doc = "The OTG Control and Status register controls the behavior and reflects the status of the OTG function of the controller.\n\nRead-write, reset value `0x000d_0000`. Fields: [`R`](gotgctl::R), [`W`](gotgctl::W)."]
pub type GOTGCTL = crate::Reg<gotgctl::GOTGCTL_SPEC>;
#[doc = "The OTG Control and Status register controls the behavior and reflects the status of the OTG function of the controller."]
pub mod gotgctl;
#[doc = "The application reads this register whenever there is an OTG interrupt and clears the bits in this register to clear the OTG interrupt.\n\nRead-write, reset value `0`. Fields: [`R`](gotgint::R), [`W`](gotgint::W)."]
pub type GOTGINT = crate::Reg<gotgint::GOTGINT_SPEC>;
#[doc = "The application reads this register whenever there is an OTG interrupt and clears the bits in this register to clear the OTG interrupt."]
pub mod gotgint;
#[doc = "This register can be used to configure the core after power-on or a change in mode. This register mainly contains AHB system-related configuration parameters. Do not change this register after the initial programming. The application must program this register before starting any transactions on either the AHB or the USB.\n\nRead-write, reset value `0`. Fields: [`R`](gahbcfg::R), [`W`](gahbcfg::W)."]
pub type GAHBCFG = crate::Reg<gahbcfg::GAHBCFG_SPEC>;
#[doc = "This register can be used to configure the core after power-on or a change in mode. This register mainly contains AHB system-related configuration parameters. Do not change this register after the initial programming. The application must program this register before starting any transactions on either the AHB or the USB."]
pub mod gahbcfg;
#[doc = "This register can be used to configure the core after power-on or when changing to Host mode or Device mode. It contains USB and USB-PHY related configuration parameters. The application must program this register before starting any transactions on either the AHB or the USB. If you are using the HSIC interface, HSIC PHY must be in reset while programming this register. Do not make changes to this register after the initial programming.\n\nRead-write, reset value `0x1000_1400`. Fields: [`R`](gusbcfg::R), [`W`](gusbcfg::W)."]
pub type GUSBCFG = crate::Reg<gusbcfg::GUSBCFG_SPEC>;
#[doc = "This register can be used to configure the core after power-on or when changing to Host mode or Device mode. It contains USB and USB-PHY related configuration parameters. The application must program this register before starting any transactions on either the AHB or the USB. If you are using the HSIC interface, HSIC PHY must be in reset while programming this register. Do not make changes to this register after the initial programming."]
pub mod gusbcfg;
#[doc = "The application uses this register to reset various hardware features inside the controller.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](grstctl::R), [`W`](grstctl::W)."]
pub type GRSTCTL = crate::Reg<grstctl::GRSTCTL_SPEC>;
#[doc = "The application uses this register to reset various hardware features inside the controller."]
pub mod grstctl;
#[doc = "This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 to the bit. The FIFO status interrupts are read only; once software reads from or writes to the FIFO while servicing these interrupts, FIFO interrupt conditions are cleared automatically. The application must clear the GINTSTS register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization. Note: Read the reset value of GINTSTS.CurMod only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires.\n\nRead-write, reset value `0x0400_0020`. Fields: [`R`](gintsts::R), [`W`](gintsts::W)."]
pub type GINTSTS = crate::Reg<gintsts::GINTSTS_SPEC>;
#[doc = "This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 to the bit. The FIFO status interrupts are read only; once software reads from or writes to the FIFO while servicing these interrupts, FIFO interrupt conditions are cleared automatically. The application must clear the GINTSTS register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization. Note: Read the reset value of GINTSTS.CurMod only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
pub mod gintsts;
#[doc = "This register works with the Interrupt Register (GINTSTS) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode.\n\nRead-write, reset value `0`. Fields: [`R`](gintmsk::R), [`W`](gintmsk::W)."]
pub type GINTMSK = crate::Reg<gintmsk::GINTMSK_SPEC>;
#[doc = "This register works with the Interrupt Register (GINTSTS) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode."]
pub mod gintmsk;
#[doc = "A read to the Receive Status Debug Read register returns the contents of the top of the Receive FIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status read when the receive FIFO is empty and returns a value of 32'h0000_0000. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation.\n\nRead-only, reset value `0`. Fields: [`R`](grxstsr::R)."]
pub type GRXSTSR = crate::Reg<grxstsr::GRXSTSR_SPEC>;
#[doc = "A read to the Receive Status Debug Read register returns the contents of the top of the Receive FIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status read when the receive FIFO is empty and returns a value of 32'h0000_0000. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation."]
pub mod grxstsr;
#[doc = "A read to the Receive Status Read and Pop register returns the contents of the top of the Receive FIFO and additionally pops the top data entry out of the RxFIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status pop/read when the receive FIFO is empty and returns a value of 32'h0000_0000. The application must only pop the Receive Status FIFO when the Receive FIFO Non-Empty bit of the Core Interrupt register (GINTSTS.RxFLvl) is asserted. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation.\n\nRead-only, reset value `0`. Fields: [`R`](grxstsp::R)."]
pub type GRXSTSP = crate::Reg<grxstsp::GRXSTSP_SPEC>;
#[doc = "A read to the Receive Status Read and Pop register returns the contents of the top of the Receive FIFO and additionally pops the top data entry out of the RxFIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status pop/read when the receive FIFO is empty and returns a value of 32'h0000_0000. The application must only pop the Receive Status FIFO when the Receive FIFO Non-Empty bit of the Core Interrupt register (GINTSTS.RxFLvl) is asserted. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation."]
pub mod grxstsp;
#[doc = "The application can program the RAM size that must be allocated to the RxFIFO.\n\nRead-write, reset value `0x0400`. Fields: [`R`](grxfsiz::R), [`W`](grxfsiz::W)."]
pub type GRXFSIZ = crate::Reg<grxfsiz::GRXFSIZ_SPEC>;
#[doc = "The application can program the RAM size that must be allocated to the RxFIFO."]
pub mod grxfsiz;
#[doc = "The application can program the RAM size and the memory start address for the Non-periodic TxFIFO Note: The fields of this register change depending on host or device mode.\n\nRead-write, reset value `0x0400_0400`. Fields: [`R`](gnptxfsiz::R), [`W`](gnptxfsiz::W)."]
pub type GNPTXFSIZ = crate::Reg<gnptxfsiz::GNPTXFSIZ_SPEC>;
#[doc = "The application can program the RAM size and the memory start address for the Non-periodic TxFIFO Note: The fields of this register change depending on host or device mode."]
pub mod gnptxfsiz;
#[doc = "In Device mode, this register is valid only in Shared FIFO operation. This read-only register contains the free space information for the Non-periodic TxFIFO and the Non-periodic Transmit Request Queue.\n\nRead-only, reset value `0x0008_0400`. Fields: [`R`](gnptxsts::R)."]
pub type GNPTXSTS = crate::Reg<gnptxsts::GNPTXSTS_SPEC>;
#[doc = "In Device mode, this register is valid only in Shared FIFO operation. This read-only register contains the free space information for the Non-periodic TxFIFO and the Non-periodic Transmit Request Queue."]
pub mod gnptxsts;
#[doc = "The application can use this register to access PHY registers. It is implemented only if Enable PHY Vendor Control Interface was selected during coreConsultant configuration (parameter OTG_VENDOR_CTL_INTERFACE = 1). For a UTMI+ PHY, the DWC_otg core uses the UTMI+ Vendor Control interface for PHY register access. For a ULPI PHY, the core uses the ULPI interface for PHY register access. The application sets Vendor Control register for PHY register access and times the PHY register access. The application polls the VStatus Done bit in this register for the completion of the PHY register access.\n\nRead-write, reset value `0`. Fields: [`R`](gpvndctl::R), [`W`](gpvndctl::W)."]
pub type GPVNDCTL = crate::Reg<gpvndctl::GPVNDCTL_SPEC>;
#[doc = "The application can use this register to access PHY registers. It is implemented only if Enable PHY Vendor Control Interface was selected during coreConsultant configuration (parameter OTG_VENDOR_CTL_INTERFACE = 1). For a UTMI+ PHY, the DWC_otg core uses the UTMI+ Vendor Control interface for PHY register access. For a ULPI PHY, the core uses the ULPI interface for PHY register access. The application sets Vendor Control register for PHY register access and times the PHY register access. The application polls the VStatus Done bit in this register for the completion of the PHY register access."]
pub mod gpvndctl;
#[doc = "This read-only register contains the release number of the core being used.\n\nRead-only, reset value `0x4f54_430a`. Fields: [`R`](gsnpsid::R)."]
pub type GSNPSID = crate::Reg<gsnpsid::GSNPSID_SPEC>;
#[doc = "This read-only register contains the release number of the core being used."]
pub mod gsnpsid;
#[doc = "This register contains the logical endpoint direction(s) selected using coreConsultant.\n\nRead-only, reset value `0`. Fields: [`R`](ghwcfg1::R)."]
pub type GHWCFG1 = crate::Reg<ghwcfg1::GHWCFG1_SPEC>;
#[doc = "This register contains the logical endpoint direction(s) selected using coreConsultant."]
pub mod ghwcfg1;
#[doc = "This register contains configuration options selected using coreConsultant.\n\nRead-only, reset value `0x239f_fed2`. Fields: [`R`](ghwcfg2::R)."]
pub type GHWCFG2 = crate::Reg<ghwcfg2::GHWCFG2_SPEC>;
#[doc = "This register contains configuration options selected using coreConsultant."]
pub mod ghwcfg2;
#[doc = "This register contains configuration options selected using coreConsultant.\n\nRead-only, reset value `0x0380_46e8`. Fields: [`R`](ghwcfg3::R)."]
pub type GHWCFG3 = crate::Reg<ghwcfg3::GHWCFG3_SPEC>;
#[doc = "This register contains configuration options selected using coreConsultant."]
pub mod ghwcfg3;
#[doc = "This register contains configuration options selected using coreConsultant. Note: Bit \\[31\\] is available only when Scatter/Gather DMA mode is enabled. When Scatter/Gather DMA mode is disabled, this field is reserved.\n\nRead-only, reset value `0xde11_aa30`. Fields: [`R`](ghwcfg4::R)."]
pub type GHWCFG4 = crate::Reg<ghwcfg4::GHWCFG4_SPEC>;
#[doc = "This register contains configuration options selected using coreConsultant. Note: Bit \\[31\\] is available only when Scatter/Gather DMA mode is enabled. When Scatter/Gather DMA mode is disabled, this field is reserved."]
pub mod ghwcfg4;
#[doc = "Register to configure the DFIFOs for the controller.\n\nRead-write, reset value `0x0380_0400`. Fields: [`R`](gdfifocfg::R), [`W`](gdfifocfg::W)."]
pub type GDFIFOCFG = crate::Reg<gdfifocfg::GDFIFOCFG_SPEC>;
#[doc = "Register to configure the DFIFOs for the controller."]
pub mod gdfifocfg;
#[doc = "This register works with the Interrupt Register (GINTSTS2) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS2 register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode.\n\nRead-write, reset value `0`. Fields: [`R`](gintmsk2::R), [`W`](gintmsk2::W)."]
pub type GINTMSK2 = crate::Reg<gintmsk2::GINTMSK2_SPEC>;
#[doc = "This register works with the Interrupt Register (GINTSTS2) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS2 register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode."]
pub mod gintmsk2;
#[doc = "This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 to the bit. The application must clear the GINTSTS2 register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization.\n\nRead-write, reset value `0`. Fields: [`R`](gintsts2::R), [`W`](gintsts2::W)."]
pub type GINTSTS2 = crate::Reg<gintsts2::GINTSTS2_SPEC>;
#[doc = "This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 to the bit. The application must clear the GINTSTS2 register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization."]
pub mod gintsts2;
#[doc = "This register holds the size and the memory start address of the Periodic TxFIFO. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires.\n\nRead-write, reset value `0x0400_0800`. Fields: [`R`](hptxfsiz::R), [`W`](hptxfsiz::W)."]
pub type HPTXFSIZ = crate::Reg<hptxfsiz::HPTXFSIZ_SPEC>;
#[doc = "This register holds the size and the memory start address of the Periodic TxFIFO. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
pub mod hptxfsiz;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0200_0600`. Fields: [`R`](dieptxf1::R), [`W`](dieptxf1::W)."]
pub type DIEPTXF1 = crate::Reg<dieptxf1::DIEPTXF1_SPEC>;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf1;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0200_0800`. Fields: [`R`](dieptxf2::R), [`W`](dieptxf2::W)."]
pub type DIEPTXF2 = crate::Reg<dieptxf2::DIEPTXF2_SPEC>;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf2;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0200_0a00`. Fields: [`R`](dieptxf3::R), [`W`](dieptxf3::W)."]
pub type DIEPTXF3 = crate::Reg<dieptxf3::DIEPTXF3_SPEC>;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf3;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0200_0c00`. Fields: [`R`](dieptxf4::R), [`W`](dieptxf4::W)."]
pub type DIEPTXF4 = crate::Reg<dieptxf4::DIEPTXF4_SPEC>;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf4;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0200_0e00`. Fields: [`R`](dieptxf5::R), [`W`](dieptxf5::W)."]
pub type DIEPTXF5 = crate::Reg<dieptxf5::DIEPTXF5_SPEC>;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf5;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0200_1000`. Fields: [`R`](dieptxf6::R), [`W`](dieptxf6::W)."]
pub type DIEPTXF6 = crate::Reg<dieptxf6::DIEPTXF6_SPEC>;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf6;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0200_1200`. Fields: [`R`](dieptxf7::R), [`W`](dieptxf7::W)."]
pub type DIEPTXF7 = crate::Reg<dieptxf7::DIEPTXF7_SPEC>;
#[doc = "This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf7;
#[doc = "This register is used to configure the controller in Host mode.\n\nRead-write, reset value `0x0200`. Fields: [`R`](hcfg::R), [`W`](hcfg::W)."]
pub type HCFG = crate::Reg<hcfg::HCFG_SPEC>;
#[doc = "This register is used to configure the controller in Host mode."]
pub mod hcfg;
#[doc = "This register is used to control the interval between two consecutive SOFs.\n\nRead-write, reset value `0xea60`. Fields: [`R`](hfir::R), [`W`](hfir::W)."]
pub type HFIR = crate::Reg<hfir::HFIR_SPEC>;
#[doc = "This register is used to control the interval between two consecutive SOFs."]
pub mod hfir;
#[doc = "This register indicates the current frame number. It also indicates the time remaining (in terms of the number of PHY clocks) in the current (micro)frame. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only when the PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires.\n\nRead-only, reset value `0x3fff`. Fields: [`R`](hfnum::R)."]
pub type HFNUM = crate::Reg<hfnum::HFNUM_SPEC>;
#[doc = "This register indicates the current frame number. It also indicates the time remaining (in terms of the number of PHY clocks) in the current (micro)frame. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only when the PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
pub mod hfnum;
#[doc = "This register contains information about the Periodic Transmit Queue in the Host controller.\n\nRead-only, reset value `0x0010_0400`. Fields: [`R`](hptxsts::R)."]
pub type HPTXSTS = crate::Reg<hptxsts::HPTXSTS_SPEC>;
#[doc = "This register contains information about the Periodic Transmit Queue in the Host controller."]
pub mod hptxsts;
#[doc = "When a significant event occurs on a channel, the Host All Channels Interrupt register interrupts the application using the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt). This is shown in the Interrupt Hierarchy figure in the databook. There is one interrupt bit per channel, up to a maximum of 16 bits. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Host Channel-n Interrupt register.\n\nRead-only, reset value `0`. Fields: [`R`](haint::R)."]
pub type HAINT = crate::Reg<haint::HAINT_SPEC>;
#[doc = "When a significant event occurs on a channel, the Host All Channels Interrupt register interrupts the application using the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt). This is shown in the Interrupt Hierarchy figure in the databook. There is one interrupt bit per channel, up to a maximum of 16 bits. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Host Channel-n Interrupt register."]
pub mod haint;
#[doc = "The Host All Channel Interrupt Mask register works with the Host All Channel Interrupt register to interrupt the application when an event occurs on a channel. There is one interrupt mask bit per channel, up to a maximum of 16 bits.\n\nRead-write, reset value `0`. Fields: [`R`](haintmsk::R), [`W`](haintmsk::W)."]
pub type HAINTMSK = crate::Reg<haintmsk::HAINTMSK_SPEC>;
#[doc = "The Host All Channel Interrupt Mask register works with the Host All Channel Interrupt register to interrupt the application when an event occurs on a channel. There is one interrupt mask bit per channel, up to a maximum of 16 bits."]
pub mod haintmsk;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented as flops. This register holds the starting address of the Frame list information.\n\nRead-write, reset value `0`. Fields: [`R`](hflbaddr::R), [`W`](hflbaddr::W)."]
#[doc(alias = "HFLBAddr")]
pub type HFLBADDR = crate::Reg<hflbaddr::HFLBADDR_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented as flops. This register holds the starting address of the Frame list information."]
pub mod hflbaddr;
#[doc = "This register is available only in Host mode. Currently, the OTG Host supports only one port. A single register holds USB port-related information such as USB reset, enable, suspend, resume, connect status, and test mode for each port. It is shown in the Interrupt Hierarchy figure in the databook. The R_SS_WC bits in this register can trigger an interrupt to the application through the Host Port Interrupt bit of the Core Interrupt register (GINTSTS.PrtInt). On a Port Interrupt, the application must read this register and clear the bit that caused the interrupt. For the R_SS_WC bits, the application must write a 1 to the bit to clear the interrupt.\n\nRead-write, reset value `0`. Fields: [`R`](hprt::R), [`W`](hprt::W)."]
pub type HPRT = crate::Reg<hprt::HPRT_SPEC>;
#[doc = "This register is available only in Host mode. Currently, the OTG Host supports only one port. A single register holds USB port-related information such as USB reset, enable, suspend, resume, connect status, and test mode for each port. It is shown in the Interrupt Hierarchy figure in the databook. The R_SS_WC bits in this register can trigger an interrupt to the application through the Host Port Interrupt bit of the Core Interrupt register (GINTSTS.PrtInt). On a Port Interrupt, the application must read this register and clear the bit that caused the interrupt. For the R_SS_WC bits, the application must write a 1 to the bit to clear the interrupt."]
pub mod hprt;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar0::R), [`W`](hcchar0::W)."]
pub type HCCHAR0 = crate::Reg<hcchar0::HCCHAR0_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar0;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt0::R), [`W`](hcsplt0::W)."]
pub type HCSPLT0 = crate::Reg<hcsplt0::HCSPLT0_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt0;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint0::R), [`W`](hcint0::W)."]
pub type HCINT0 = crate::Reg<hcint0::HCINT0_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint0;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk0::R), [`W`](hcintmsk0::W)."]
pub type HCINTMSK0 = crate::Reg<hcintmsk0::HCINTMSK0_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk0;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz0::R), [`W`](hctsiz0::W)."]
pub type HCTSIZ0 = crate::Reg<hctsiz0::HCTSIZ0_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz0;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma0::R), [`W`](hcdma0::W)."]
pub type HCDMA0 = crate::Reg<hcdma0::HCDMA0_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma0;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab0::R)."]
pub type HCDMAB0 = crate::Reg<hcdmab0::HCDMAB0_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab0;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar1::R), [`W`](hcchar1::W)."]
pub type HCCHAR1 = crate::Reg<hcchar1::HCCHAR1_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar1;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt1::R), [`W`](hcsplt1::W)."]
pub type HCSPLT1 = crate::Reg<hcsplt1::HCSPLT1_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt1;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint1::R), [`W`](hcint1::W)."]
pub type HCINT1 = crate::Reg<hcint1::HCINT1_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint1;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk1::R), [`W`](hcintmsk1::W)."]
pub type HCINTMSK1 = crate::Reg<hcintmsk1::HCINTMSK1_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk1;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz1::R), [`W`](hctsiz1::W)."]
pub type HCTSIZ1 = crate::Reg<hctsiz1::HCTSIZ1_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz1;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma1::R), [`W`](hcdma1::W)."]
pub type HCDMA1 = crate::Reg<hcdma1::HCDMA1_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma1;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab1::R)."]
pub type HCDMAB1 = crate::Reg<hcdmab1::HCDMAB1_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab1;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar2::R), [`W`](hcchar2::W)."]
pub type HCCHAR2 = crate::Reg<hcchar2::HCCHAR2_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar2;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt2::R), [`W`](hcsplt2::W)."]
pub type HCSPLT2 = crate::Reg<hcsplt2::HCSPLT2_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt2;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint2::R), [`W`](hcint2::W)."]
pub type HCINT2 = crate::Reg<hcint2::HCINT2_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint2;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk2::R), [`W`](hcintmsk2::W)."]
pub type HCINTMSK2 = crate::Reg<hcintmsk2::HCINTMSK2_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk2;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz2::R), [`W`](hctsiz2::W)."]
pub type HCTSIZ2 = crate::Reg<hctsiz2::HCTSIZ2_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz2;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma2::R), [`W`](hcdma2::W)."]
pub type HCDMA2 = crate::Reg<hcdma2::HCDMA2_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma2;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab2::R)."]
pub type HCDMAB2 = crate::Reg<hcdmab2::HCDMAB2_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab2;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar3::R), [`W`](hcchar3::W)."]
pub type HCCHAR3 = crate::Reg<hcchar3::HCCHAR3_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar3;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt3::R), [`W`](hcsplt3::W)."]
pub type HCSPLT3 = crate::Reg<hcsplt3::HCSPLT3_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt3;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint3::R), [`W`](hcint3::W)."]
pub type HCINT3 = crate::Reg<hcint3::HCINT3_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint3;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk3::R), [`W`](hcintmsk3::W)."]
pub type HCINTMSK3 = crate::Reg<hcintmsk3::HCINTMSK3_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk3;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz3::R), [`W`](hctsiz3::W)."]
pub type HCTSIZ3 = crate::Reg<hctsiz3::HCTSIZ3_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz3;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma3::R), [`W`](hcdma3::W)."]
pub type HCDMA3 = crate::Reg<hcdma3::HCDMA3_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma3;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab3::R)."]
pub type HCDMAB3 = crate::Reg<hcdmab3::HCDMAB3_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab3;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar4::R), [`W`](hcchar4::W)."]
pub type HCCHAR4 = crate::Reg<hcchar4::HCCHAR4_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar4;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt4::R), [`W`](hcsplt4::W)."]
pub type HCSPLT4 = crate::Reg<hcsplt4::HCSPLT4_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt4;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint4::R), [`W`](hcint4::W)."]
pub type HCINT4 = crate::Reg<hcint4::HCINT4_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint4;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk4::R), [`W`](hcintmsk4::W)."]
pub type HCINTMSK4 = crate::Reg<hcintmsk4::HCINTMSK4_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk4;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz4::R), [`W`](hctsiz4::W)."]
pub type HCTSIZ4 = crate::Reg<hctsiz4::HCTSIZ4_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz4;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma4::R), [`W`](hcdma4::W)."]
pub type HCDMA4 = crate::Reg<hcdma4::HCDMA4_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma4;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab4::R)."]
pub type HCDMAB4 = crate::Reg<hcdmab4::HCDMAB4_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab4;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar5::R), [`W`](hcchar5::W)."]
pub type HCCHAR5 = crate::Reg<hcchar5::HCCHAR5_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar5;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt5::R), [`W`](hcsplt5::W)."]
pub type HCSPLT5 = crate::Reg<hcsplt5::HCSPLT5_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt5;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint5::R), [`W`](hcint5::W)."]
pub type HCINT5 = crate::Reg<hcint5::HCINT5_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint5;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk5::R), [`W`](hcintmsk5::W)."]
pub type HCINTMSK5 = crate::Reg<hcintmsk5::HCINTMSK5_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk5;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz5::R), [`W`](hctsiz5::W)."]
pub type HCTSIZ5 = crate::Reg<hctsiz5::HCTSIZ5_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz5;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma5::R), [`W`](hcdma5::W)."]
pub type HCDMA5 = crate::Reg<hcdma5::HCDMA5_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma5;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab5::R)."]
pub type HCDMAB5 = crate::Reg<hcdmab5::HCDMAB5_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab5;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar6::R), [`W`](hcchar6::W)."]
pub type HCCHAR6 = crate::Reg<hcchar6::HCCHAR6_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar6;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt6::R), [`W`](hcsplt6::W)."]
pub type HCSPLT6 = crate::Reg<hcsplt6::HCSPLT6_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt6;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint6::R), [`W`](hcint6::W)."]
pub type HCINT6 = crate::Reg<hcint6::HCINT6_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint6;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk6::R), [`W`](hcintmsk6::W)."]
pub type HCINTMSK6 = crate::Reg<hcintmsk6::HCINTMSK6_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk6;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz6::R), [`W`](hctsiz6::W)."]
pub type HCTSIZ6 = crate::Reg<hctsiz6::HCTSIZ6_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz6;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma6::R), [`W`](hcdma6::W)."]
pub type HCDMA6 = crate::Reg<hcdma6::HCDMA6_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma6;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab6::R)."]
pub type HCDMAB6 = crate::Reg<hcdmab6::HCDMAB6_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab6;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar7::R), [`W`](hcchar7::W)."]
pub type HCCHAR7 = crate::Reg<hcchar7::HCCHAR7_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar7;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt7::R), [`W`](hcsplt7::W)."]
pub type HCSPLT7 = crate::Reg<hcsplt7::HCSPLT7_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt7;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint7::R), [`W`](hcint7::W)."]
pub type HCINT7 = crate::Reg<hcint7::HCINT7_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint7;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk7::R), [`W`](hcintmsk7::W)."]
pub type HCINTMSK7 = crate::Reg<hcintmsk7::HCINTMSK7_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk7;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz7::R), [`W`](hctsiz7::W)."]
pub type HCTSIZ7 = crate::Reg<hctsiz7::HCTSIZ7_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz7;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma7::R), [`W`](hcdma7::W)."]
pub type HCDMA7 = crate::Reg<hcdma7::HCDMA7_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma7;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab7::R)."]
pub type HCDMAB7 = crate::Reg<hcdmab7::HCDMAB7_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab7;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar8::R), [`W`](hcchar8::W)."]
pub type HCCHAR8 = crate::Reg<hcchar8::HCCHAR8_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar8;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt8::R), [`W`](hcsplt8::W)."]
pub type HCSPLT8 = crate::Reg<hcsplt8::HCSPLT8_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt8;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint8::R), [`W`](hcint8::W)."]
pub type HCINT8 = crate::Reg<hcint8::HCINT8_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint8;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk8::R), [`W`](hcintmsk8::W)."]
pub type HCINTMSK8 = crate::Reg<hcintmsk8::HCINTMSK8_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk8;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz8::R), [`W`](hctsiz8::W)."]
pub type HCTSIZ8 = crate::Reg<hctsiz8::HCTSIZ8_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz8;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma8::R), [`W`](hcdma8::W)."]
pub type HCDMA8 = crate::Reg<hcdma8::HCDMA8_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma8;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab8::R)."]
pub type HCDMAB8 = crate::Reg<hcdmab8::HCDMAB8_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab8;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar9::R), [`W`](hcchar9::W)."]
pub type HCCHAR9 = crate::Reg<hcchar9::HCCHAR9_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar9;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt9::R), [`W`](hcsplt9::W)."]
pub type HCSPLT9 = crate::Reg<hcsplt9::HCSPLT9_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt9;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint9::R), [`W`](hcint9::W)."]
pub type HCINT9 = crate::Reg<hcint9::HCINT9_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint9;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk9::R), [`W`](hcintmsk9::W)."]
pub type HCINTMSK9 = crate::Reg<hcintmsk9::HCINTMSK9_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk9;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz9::R), [`W`](hctsiz9::W)."]
pub type HCTSIZ9 = crate::Reg<hctsiz9::HCTSIZ9_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz9;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma9::R), [`W`](hcdma9::W)."]
pub type HCDMA9 = crate::Reg<hcdma9::HCDMA9_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma9;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab9::R)."]
pub type HCDMAB9 = crate::Reg<hcdmab9::HCDMAB9_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab9;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar10::R), [`W`](hcchar10::W)."]
pub type HCCHAR10 = crate::Reg<hcchar10::HCCHAR10_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar10;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt10::R), [`W`](hcsplt10::W)."]
pub type HCSPLT10 = crate::Reg<hcsplt10::HCSPLT10_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt10;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint10::R), [`W`](hcint10::W)."]
pub type HCINT10 = crate::Reg<hcint10::HCINT10_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint10;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk10::R), [`W`](hcintmsk10::W)."]
pub type HCINTMSK10 = crate::Reg<hcintmsk10::HCINTMSK10_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk10;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz10::R), [`W`](hctsiz10::W)."]
pub type HCTSIZ10 = crate::Reg<hctsiz10::HCTSIZ10_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz10;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma10::R), [`W`](hcdma10::W)."]
pub type HCDMA10 = crate::Reg<hcdma10::HCDMA10_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma10;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab10::R)."]
pub type HCDMAB10 = crate::Reg<hcdmab10::HCDMAB10_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab10;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar11::R), [`W`](hcchar11::W)."]
pub type HCCHAR11 = crate::Reg<hcchar11::HCCHAR11_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar11;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt11::R), [`W`](hcsplt11::W)."]
pub type HCSPLT11 = crate::Reg<hcsplt11::HCSPLT11_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt11;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint11::R), [`W`](hcint11::W)."]
pub type HCINT11 = crate::Reg<hcint11::HCINT11_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint11;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk11::R), [`W`](hcintmsk11::W)."]
pub type HCINTMSK11 = crate::Reg<hcintmsk11::HCINTMSK11_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk11;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz11::R), [`W`](hctsiz11::W)."]
pub type HCTSIZ11 = crate::Reg<hctsiz11::HCTSIZ11_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz11;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma11::R), [`W`](hcdma11::W)."]
pub type HCDMA11 = crate::Reg<hcdma11::HCDMA11_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma11;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab11::R)."]
pub type HCDMAB11 = crate::Reg<hcdmab11::HCDMAB11_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab11;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar12::R), [`W`](hcchar12::W)."]
pub type HCCHAR12 = crate::Reg<hcchar12::HCCHAR12_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar12;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt12::R), [`W`](hcsplt12::W)."]
pub type HCSPLT12 = crate::Reg<hcsplt12::HCSPLT12_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt12;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint12::R), [`W`](hcint12::W)."]
pub type HCINT12 = crate::Reg<hcint12::HCINT12_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint12;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk12::R), [`W`](hcintmsk12::W)."]
pub type HCINTMSK12 = crate::Reg<hcintmsk12::HCINTMSK12_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk12;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz12::R), [`W`](hctsiz12::W)."]
pub type HCTSIZ12 = crate::Reg<hctsiz12::HCTSIZ12_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz12;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma12::R), [`W`](hcdma12::W)."]
pub type HCDMA12 = crate::Reg<hcdma12::HCDMA12_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma12;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab12::R)."]
pub type HCDMAB12 = crate::Reg<hcdmab12::HCDMAB12_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab12;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar13::R), [`W`](hcchar13::W)."]
pub type HCCHAR13 = crate::Reg<hcchar13::HCCHAR13_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar13;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt13::R), [`W`](hcsplt13::W)."]
pub type HCSPLT13 = crate::Reg<hcsplt13::HCSPLT13_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt13;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint13::R), [`W`](hcint13::W)."]
pub type HCINT13 = crate::Reg<hcint13::HCINT13_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint13;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk13::R), [`W`](hcintmsk13::W)."]
pub type HCINTMSK13 = crate::Reg<hcintmsk13::HCINTMSK13_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk13;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz13::R), [`W`](hctsiz13::W)."]
pub type HCTSIZ13 = crate::Reg<hctsiz13::HCTSIZ13_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz13;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma13::R), [`W`](hcdma13::W)."]
pub type HCDMA13 = crate::Reg<hcdma13::HCDMA13_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma13;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab13::R)."]
pub type HCDMAB13 = crate::Reg<hcdmab13::HCDMAB13_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab13;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar14::R), [`W`](hcchar14::W)."]
pub type HCCHAR14 = crate::Reg<hcchar14::HCCHAR14_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar14;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt14::R), [`W`](hcsplt14::W)."]
pub type HCSPLT14 = crate::Reg<hcsplt14::HCSPLT14_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt14;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint14::R), [`W`](hcint14::W)."]
pub type HCINT14 = crate::Reg<hcint14::HCINT14_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint14;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk14::R), [`W`](hcintmsk14::W)."]
pub type HCINTMSK14 = crate::Reg<hcintmsk14::HCINTMSK14_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk14;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz14::R), [`W`](hctsiz14::W)."]
pub type HCTSIZ14 = crate::Reg<hctsiz14::HCTSIZ14_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz14;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma14::R), [`W`](hcdma14::W)."]
pub type HCDMA14 = crate::Reg<hcdma14::HCDMA14_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma14;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab14::R)."]
pub type HCDMAB14 = crate::Reg<hcdmab14::HCDMAB14_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab14;
#[doc = "This register contains the characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcchar15::R), [`W`](hcchar15::W)."]
pub type HCCHAR15 = crate::Reg<hcchar15::HCCHAR15_SPEC>;
#[doc = "This register contains the characteristics of the Host Channel."]
pub mod hcchar15;
#[doc = "This register contains the Split characteristics of the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hcsplt15::R), [`W`](hcsplt15::W)."]
pub type HCSPLT15 = crate::Reg<hcsplt15::HCSPLT15_SPEC>;
#[doc = "This register contains the Split characteristics of the Host Channel."]
pub mod hcsplt15;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint15::R), [`W`](hcint15::W)."]
pub type HCINT15 = crate::Reg<hcint15::HCINT15_SPEC>;
#[doc = "This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint15;
#[doc = "This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk15::R), [`W`](hcintmsk15::W)."]
pub type HCINTMSK15 = crate::Reg<hcintmsk15::HCINTMSK15_SPEC>;
#[doc = "This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk15;
#[doc = "This register reflects the transfer size for the Host Channel.\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz15::R), [`W`](hctsiz15::W)."]
pub type HCTSIZ15 = crate::Reg<hctsiz15::HCTSIZ15_SPEC>;
#[doc = "This register reflects the transfer size for the Host Channel."]
pub mod hctsiz15;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma15::R), [`W`](hcdma15::W)."]
pub type HCDMA15 = crate::Reg<hcdma15::HCDMA15_SPEC>;
#[doc = "This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma15;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab15::R)."]
pub type HCDMAB15 = crate::Reg<hcdmab15::HCDMAB15_SPEC>;
#[doc = "This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab15;
#[doc = "This register configures the core in Device mode after power-on or after certain control commands or enumeration. Do not make changes to this register after initial programming.\n\nRead-write, reset value `0x0802_0000`. Fields: [`R`](dcfg::R), [`W`](dcfg::W)."]
pub type DCFG = crate::Reg<dcfg::DCFG_SPEC>;
#[doc = "This register configures the core in Device mode after power-on or after certain control commands or enumeration. Do not make changes to this register after initial programming."]
pub mod dcfg;
#[doc = "This register is used to control the characteristics of the Device controller.\n\nRead-write, reset value `0x02`. Fields: [`R`](dctl::R), [`W`](dctl::W)."]
pub type DCTL = crate::Reg<dctl::DCTL_SPEC>;
#[doc = "This register is used to control the characteristics of the Device controller."]
pub mod dctl;
#[doc = "This register indicates the status of the core with respect to USB-related events. It must be read on interrupts from Device All Interrupts (DAINT) register.\n\nRead-only, reset value `0x02`. Fields: [`R`](dsts::R)."]
pub type DSTS = crate::Reg<dsts::DSTS_SPEC>;
#[doc = "This register indicates the status of the core with respect to USB-related events. It must be read on interrupts from Device All Interrupts (DAINT) register."]
pub mod dsts;
#[doc = "This register works with each of the Device IN Endpoint Interrupt (DIEPINTn) registers for all endpoints to generate an interrupt per IN endpoint. The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing to the corresponding bit in this register. Status bits are masked by default.\n\nRead-write, reset value `0`. Fields: [`R`](diepmsk::R), [`W`](diepmsk::W)."]
pub type DIEPMSK = crate::Reg<diepmsk::DIEPMSK_SPEC>;
#[doc = "This register works with each of the Device IN Endpoint Interrupt (DIEPINTn) registers for all endpoints to generate an interrupt per IN endpoint. The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing to the corresponding bit in this register. Status bits are masked by default."]
pub mod diepmsk;
#[doc = "This register works with each of the Device OUT Endpoint Interrupt (DOEPINTn) registers for all endpoints to generate an interrupt per OUT endpoint. The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing into the corresponding bit in this register. Status bits are masked by default.\n\nRead-write, reset value `0`. Fields: [`R`](doepmsk::R), [`W`](doepmsk::W)."]
pub type DOEPMSK = crate::Reg<doepmsk::DOEPMSK_SPEC>;
#[doc = "This register works with each of the Device OUT Endpoint Interrupt (DOEPINTn) registers for all endpoints to generate an interrupt per OUT endpoint. The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing into the corresponding bit in this register. Status bits are masked by default."]
pub mod doepmsk;
#[doc = "When a significant event occurs on an endpoint, a Device All Endpoints Interrupt register interrupts the application using the Device OUT Endpoints Interrupt bit or Device IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively). This is shown in Figure 5-2. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn).\n\nRead-only, reset value `0`. Fields: [`R`](daint::R)."]
pub type DAINT = crate::Reg<daint::DAINT_SPEC>;
#[doc = "When a significant event occurs on an endpoint, a Device All Endpoints Interrupt register interrupts the application using the Device OUT Endpoints Interrupt bit or Device IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively). This is shown in Figure 5-2. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn)."]
pub mod daint;
#[doc = "The Device Endpoint Interrupt Mask register works with the Device Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device All Endpoints Interrupt (DAINT) register bit corresponding to that interrupt is still set.\n\nRead-write, reset value `0`. Fields: [`R`](daintmsk::R), [`W`](daintmsk::W)."]
pub type DAINTMSK = crate::Reg<daintmsk::DAINTMSK_SPEC>;
#[doc = "The Device Endpoint Interrupt Mask register works with the Device Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device All Endpoints Interrupt (DAINT) register bit corresponding to that interrupt is still set."]
pub mod daintmsk;
#[doc = "This register specifies the VBUS discharge time after VBUS pulsing during SRP.\n\nRead-write, reset value `0x17d7`. Fields: [`R`](dvbusdis::R), [`W`](dvbusdis::W)."]
pub type DVBUSDIS = crate::Reg<dvbusdis::DVBUSDIS_SPEC>;
#[doc = "This register specifies the VBUS discharge time after VBUS pulsing during SRP."]
pub mod dvbusdis;
#[doc = "This register contains the VBUS pulsing time during SRP.\n\nRead-write, reset value `0x05b8`. Fields: [`R`](dvbuspulse::R), [`W`](dvbuspulse::W)."]
pub type DVBUSPULSE = crate::Reg<dvbuspulse::DVBUSPULSE_SPEC>;
#[doc = "This register contains the VBUS pulsing time during SRP."]
pub mod dvbuspulse;
#[doc = "This register contains the Receive and Transmit Threshold characteristics of the Device controller.\n\nRead-write, reset value `0x0810_0020`. Fields: [`R`](dthrctl::R), [`W`](dthrctl::W)."]
pub type DTHRCTL = crate::Reg<dthrctl::DTHRCTL_SPEC>;
#[doc = "This register contains the Receive and Transmit Threshold characteristics of the Device controller."]
pub mod dthrctl;
#[doc = "This register is valid only in Dedicated FIFO operation (OTG_EN_DED_TX_FIFO = 1). This register is used to control the IN endpoint FIFO empty interrupt generation (DIEPINTn.TxfEmp).\n\nRead-write, reset value `0`. Fields: [`R`](diepempmsk::R), [`W`](diepempmsk::W)."]
pub type DIEPEMPMSK = crate::Reg<diepempmsk::DIEPEMPMSK_SPEC>;
#[doc = "This register is valid only in Dedicated FIFO operation (OTG_EN_DED_TX_FIFO = 1). This register is used to control the IN endpoint FIFO empty interrupt generation (DIEPINTn.TxfEmp)."]
pub mod diepempmsk;
#[doc = "This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT on page 121=1. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn). The interrupt is automatically cleared once the DOEPINTn/DIEPINTn interrupt is cleared by the application.\n\nRead-only, reset value `0`. Fields: [`R`](deachint::R)."]
pub type DEACHINT = crate::Reg<deachint::DEACHINT_SPEC>;
#[doc = "This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT on page 121=1. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn). The interrupt is automatically cleared once the DOEPINTn/DIEPINTn interrupt is cleared by the application."]
pub mod deachint;
#[doc = "This register is available only when parameter OTG_MULTI_PROC_INTRPT=1. The Device Each Endpoint Interrupt Mask register works with the Device Each Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device Each Endpoints Interrupt (DEACHINT) register bit corresponding to that interrupt remains set.\n\nRead-write, reset value `0`. Fields: [`R`](deachintmsk::R), [`W`](deachintmsk::W)."]
pub type DEACHINTMSK = crate::Reg<deachintmsk::DEACHINTMSK_SPEC>;
#[doc = "This register is available only when parameter OTG_MULTI_PROC_INTRPT=1. The Device Each Endpoint Interrupt Mask register works with the Device Each Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device Each Endpoints Interrupt (DEACHINT) register bit corresponding to that interrupt remains set."]
pub mod deachintmsk;
#[doc = "This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT on page 121=1. These registers are endpoint-specific mask registers for (DIEPINTn). The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing 0 to the corresponding bit in this register. Status bits are masked by default. - Mask interrupt: 1'b0 - Unmask interrupt: 1'b1\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk0::R), [`W`](diepeachmsk0::W)."]
pub type DIEPEACHMSK0 = crate::Reg<diepeachmsk0::DIEPEACHMSK0_SPEC>;
#[doc = "This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT on page 121=1. These registers are endpoint-specific mask registers for (DIEPINTn). The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing 0 to the corresponding bit in this register. Status bits are masked by default. - Mask interrupt: 1'b0 - Unmask interrupt: 1'b1"]
pub mod diepeachmsk0;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk1::R), [`W`](diepeachmsk1::W)."]
pub type DIEPEACHMSK1 = crate::Reg<diepeachmsk1::DIEPEACHMSK1_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk1;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk2::R), [`W`](diepeachmsk2::W)."]
pub type DIEPEACHMSK2 = crate::Reg<diepeachmsk2::DIEPEACHMSK2_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk2;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk3::R), [`W`](diepeachmsk3::W)."]
pub type DIEPEACHMSK3 = crate::Reg<diepeachmsk3::DIEPEACHMSK3_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk3;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk4::R), [`W`](diepeachmsk4::W)."]
pub type DIEPEACHMSK4 = crate::Reg<diepeachmsk4::DIEPEACHMSK4_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk4;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk5::R), [`W`](diepeachmsk5::W)."]
pub type DIEPEACHMSK5 = crate::Reg<diepeachmsk5::DIEPEACHMSK5_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk5;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk6::R), [`W`](diepeachmsk6::W)."]
pub type DIEPEACHMSK6 = crate::Reg<diepeachmsk6::DIEPEACHMSK6_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk6;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk7::R), [`W`](diepeachmsk7::W)."]
pub type DIEPEACHMSK7 = crate::Reg<diepeachmsk7::DIEPEACHMSK7_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk7;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk8::R), [`W`](diepeachmsk8::W)."]
pub type DIEPEACHMSK8 = crate::Reg<diepeachmsk8::DIEPEACHMSK8_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk8;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk9::R), [`W`](diepeachmsk9::W)."]
pub type DIEPEACHMSK9 = crate::Reg<diepeachmsk9::DIEPEACHMSK9_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk9;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk10::R), [`W`](diepeachmsk10::W)."]
pub type DIEPEACHMSK10 = crate::Reg<diepeachmsk10::DIEPEACHMSK10_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk10;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk11::R), [`W`](diepeachmsk11::W)."]
pub type DIEPEACHMSK11 = crate::Reg<diepeachmsk11::DIEPEACHMSK11_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk11;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk12::R), [`W`](diepeachmsk12::W)."]
pub type DIEPEACHMSK12 = crate::Reg<diepeachmsk12::DIEPEACHMSK12_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk12;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk13::R), [`W`](diepeachmsk13::W)."]
pub type DIEPEACHMSK13 = crate::Reg<diepeachmsk13::DIEPEACHMSK13_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk13;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk14::R), [`W`](diepeachmsk14::W)."]
pub type DIEPEACHMSK14 = crate::Reg<diepeachmsk14::DIEPEACHMSK14_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk14;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepeachmsk15::R), [`W`](diepeachmsk15::W)."]
pub type DIEPEACHMSK15 = crate::Reg<diepeachmsk15::DIEPEACHMSK15_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepeachmsk15;
#[doc = "This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT=1. These registers are endpoint specific mask registers for (DOEPINTn). The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing 0 to the corresponding bit in this register. Status bits are masked by default.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk0::R), [`W`](doepeachmsk0::W)."]
pub type DOEPEACHMSK0 = crate::Reg<doepeachmsk0::DOEPEACHMSK0_SPEC>;
#[doc = "This register is available in device mode and only when parameter OTG_MULTI_PROC_INTRPT=1. These registers are endpoint specific mask registers for (DOEPINTn). The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing 0 to the corresponding bit in this register. Status bits are masked by default."]
pub mod doepeachmsk0;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk1::R), [`W`](doepeachmsk1::W)."]
pub type DOEPEACHMSK1 = crate::Reg<doepeachmsk1::DOEPEACHMSK1_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk1;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk2::R), [`W`](doepeachmsk2::W)."]
pub type DOEPEACHMSK2 = crate::Reg<doepeachmsk2::DOEPEACHMSK2_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk2;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk3::R), [`W`](doepeachmsk3::W)."]
pub type DOEPEACHMSK3 = crate::Reg<doepeachmsk3::DOEPEACHMSK3_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk3;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk4::R), [`W`](doepeachmsk4::W)."]
pub type DOEPEACHMSK4 = crate::Reg<doepeachmsk4::DOEPEACHMSK4_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk4;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk5::R), [`W`](doepeachmsk5::W)."]
pub type DOEPEACHMSK5 = crate::Reg<doepeachmsk5::DOEPEACHMSK5_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk5;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk6::R), [`W`](doepeachmsk6::W)."]
pub type DOEPEACHMSK6 = crate::Reg<doepeachmsk6::DOEPEACHMSK6_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk6;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk7::R), [`W`](doepeachmsk7::W)."]
pub type DOEPEACHMSK7 = crate::Reg<doepeachmsk7::DOEPEACHMSK7_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk7;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk8::R), [`W`](doepeachmsk8::W)."]
pub type DOEPEACHMSK8 = crate::Reg<doepeachmsk8::DOEPEACHMSK8_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk8;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk9::R), [`W`](doepeachmsk9::W)."]
pub type DOEPEACHMSK9 = crate::Reg<doepeachmsk9::DOEPEACHMSK9_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk9;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk10::R), [`W`](doepeachmsk10::W)."]
pub type DOEPEACHMSK10 = crate::Reg<doepeachmsk10::DOEPEACHMSK10_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk10;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk11::R), [`W`](doepeachmsk11::W)."]
pub type DOEPEACHMSK11 = crate::Reg<doepeachmsk11::DOEPEACHMSK11_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk11;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk12::R), [`W`](doepeachmsk12::W)."]
pub type DOEPEACHMSK12 = crate::Reg<doepeachmsk12::DOEPEACHMSK12_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk12;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk13::R), [`W`](doepeachmsk13::W)."]
pub type DOEPEACHMSK13 = crate::Reg<doepeachmsk13::DOEPEACHMSK13_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk13;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk14::R), [`W`](doepeachmsk14::W)."]
pub type DOEPEACHMSK14 = crate::Reg<doepeachmsk14::DOEPEACHMSK14_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk14;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](doepeachmsk15::R), [`W`](doepeachmsk15::W)."]
pub type DOEPEACHMSK15 = crate::Reg<doepeachmsk15::DOEPEACHMSK15_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoints of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod doepeachmsk15;
#[doc = "This register is used to control the characteristics of the IN Endpoint 0 of the Device controller.\n\nRead-write, reset value `0x8000`. Fields: [`R`](diepctl0::R), [`W`](diepctl0::W)."]
pub type DIEPCTL0 = crate::Reg<diepctl0::DIEPCTL0_SPEC>;
#[doc = "This register is used to control the characteristics of the IN Endpoint 0 of the Device controller."]
pub mod diepctl0;
#[doc = "This register indicates the status of an endpoint with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the OUT Endpoints Interrupt bit or IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively) is set. Before the application can read this register, it must first read the Device All Endpoints Interrupt (DAINT) register to get the exact endpoint number for the Device Endpoint-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the DAINT and GINTSTS registers\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint0::R), [`W`](diepint0::W)."]
pub type DIEPINT0 = crate::Reg<diepint0::DIEPINT0_SPEC>;
#[doc = "This register indicates the status of an endpoint with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the OUT Endpoints Interrupt bit or IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively) is set. Before the application can read this register, it must first read the Device All Endpoints Interrupt (DAINT) register to get the exact endpoint number for the Device Endpoint-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the DAINT and GINTSTS registers"]
pub mod diepint0;
#[doc = "The application must modify this register before enabling endpoint 0. Once endpoint 0 is enabled using Endpoint Enable bit of the Device Control Endpoint 0 Control registers (DIEPCTL0.EPEna/DOEPCTL0.EPEna), the core modifies this register. The application can only read this register once the core has cleared the Endpoint Enable bit. Nonzero endpoints use the registers for endpoints 115. When Scatter/Gather DMA mode is enabled, this register must not be programmed by the application. If the application reads this register when Scatter/Gather DMA mode is enabled, the core returns all zeros.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz0::R), [`W`](dieptsiz0::W)."]
pub type DIEPTSIZ0 = crate::Reg<dieptsiz0::DIEPTSIZ0_SPEC>;
#[doc = "The application must modify this register before enabling endpoint 0. Once endpoint 0 is enabled using Endpoint Enable bit of the Device Control Endpoint 0 Control registers (DIEPCTL0.EPEna/DOEPCTL0.EPEna), the core modifies this register. The application can only read this register once the core has cleared the Endpoint Enable bit. Nonzero endpoints use the registers for endpoints 115. When Scatter/Gather DMA mode is enabled, this register must not be programmed by the application. If the application reads this register when Scatter/Gather DMA mode is enabled, the core returns all zeros."]
pub mod dieptsiz0;
#[doc = "This register contains the DMA Address for the IN Endpoint 0 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma0::R), [`W`](diepdma0::W)."]
pub type DIEPDMA0 = crate::Reg<diepdma0::DIEPDMA0_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 0 of the Device controller."]
pub mod diepdma0;
#[doc = "This register contains information about the IN Endpoint Transmit FIFO of the Device controller.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts0::R)."]
pub type DTXFSTS0 = crate::Reg<dtxfsts0::DTXFSTS0_SPEC>;
#[doc = "This register contains information about the IN Endpoint Transmit FIFO of the Device controller."]
pub mod dtxfsts0;
#[doc = "This register contains the DMA Buffer Address for the IN Endpoint 0 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab0::R)."]
pub type DIEPDMAB0 = crate::Reg<diepdmab0::DIEPDMAB0_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the IN Endpoint 0 of the Device controller."]
pub mod diepdmab0;
#[doc = "This register is used to control the characteristics of Endpoint 1. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl1::R), [`W`](diepctl1::W)."]
pub type DIEPCTL1 = crate::Reg<diepctl1::DIEPCTL1_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 1. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl1;
#[doc = "This register contains the interrupts for the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint1::R), [`W`](diepint1::W)."]
pub type DIEPINT1 = crate::Reg<diepint1::DIEPINT1_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint1;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz1::R), [`W`](dieptsiz1::W)."]
pub type DIEPTSIZ1 = crate::Reg<dieptsiz1::DIEPTSIZ1_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz1;
#[doc = "This register contains the DMA Address for the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma1::R), [`W`](diepdma1::W)."]
pub type DIEPDMA1 = crate::Reg<diepdma1::DIEPDMA1_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma1;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts1::R)."]
pub type DTXFSTS1 = crate::Reg<dtxfsts1::DTXFSTS1_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts1;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab1::R)."]
pub type DIEPDMAB1 = crate::Reg<diepdmab1::DIEPDMAB1_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 1 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab1;
#[doc = "This register is used to control the characteristics of Endpoint 2. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl2::R), [`W`](diepctl2::W)."]
pub type DIEPCTL2 = crate::Reg<diepctl2::DIEPCTL2_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 2. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl2;
#[doc = "This register contains the interrupts for the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint2::R), [`W`](diepint2::W)."]
pub type DIEPINT2 = crate::Reg<diepint2::DIEPINT2_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint2;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz2::R), [`W`](dieptsiz2::W)."]
pub type DIEPTSIZ2 = crate::Reg<dieptsiz2::DIEPTSIZ2_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz2;
#[doc = "This register contains the DMA Address for the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma2::R), [`W`](diepdma2::W)."]
pub type DIEPDMA2 = crate::Reg<diepdma2::DIEPDMA2_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma2;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts2::R)."]
pub type DTXFSTS2 = crate::Reg<dtxfsts2::DTXFSTS2_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts2;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab2::R)."]
pub type DIEPDMAB2 = crate::Reg<diepdmab2::DIEPDMAB2_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 2 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab2;
#[doc = "This register is used to control the characteristics of Endpoint 3. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl3::R), [`W`](diepctl3::W)."]
pub type DIEPCTL3 = crate::Reg<diepctl3::DIEPCTL3_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 3. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl3;
#[doc = "This register contains the interrupts for the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint3::R), [`W`](diepint3::W)."]
pub type DIEPINT3 = crate::Reg<diepint3::DIEPINT3_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint3;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz3::R), [`W`](dieptsiz3::W)."]
pub type DIEPTSIZ3 = crate::Reg<dieptsiz3::DIEPTSIZ3_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz3;
#[doc = "This register contains the DMA Address for the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma3::R), [`W`](diepdma3::W)."]
pub type DIEPDMA3 = crate::Reg<diepdma3::DIEPDMA3_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma3;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts3::R)."]
pub type DTXFSTS3 = crate::Reg<dtxfsts3::DTXFSTS3_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts3;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab3::R)."]
pub type DIEPDMAB3 = crate::Reg<diepdmab3::DIEPDMAB3_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 3 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab3;
#[doc = "This register is used to control the characteristics of Endpoint 4. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl4::R), [`W`](diepctl4::W)."]
pub type DIEPCTL4 = crate::Reg<diepctl4::DIEPCTL4_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 4. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl4;
#[doc = "This register contains the interrupts for the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint4::R), [`W`](diepint4::W)."]
pub type DIEPINT4 = crate::Reg<diepint4::DIEPINT4_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint4;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz4::R), [`W`](dieptsiz4::W)."]
pub type DIEPTSIZ4 = crate::Reg<dieptsiz4::DIEPTSIZ4_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz4;
#[doc = "This register contains the DMA Address for the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma4::R), [`W`](diepdma4::W)."]
pub type DIEPDMA4 = crate::Reg<diepdma4::DIEPDMA4_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma4;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts4::R)."]
pub type DTXFSTS4 = crate::Reg<dtxfsts4::DTXFSTS4_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts4;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab4::R)."]
pub type DIEPDMAB4 = crate::Reg<diepdmab4::DIEPDMAB4_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 4 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab4;
#[doc = "This register is used to control the characteristics of Endpoint 5. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl5::R), [`W`](diepctl5::W)."]
pub type DIEPCTL5 = crate::Reg<diepctl5::DIEPCTL5_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 5. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl5;
#[doc = "This register contains the interrupts for the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint5::R), [`W`](diepint5::W)."]
pub type DIEPINT5 = crate::Reg<diepint5::DIEPINT5_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint5;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz5::R), [`W`](dieptsiz5::W)."]
pub type DIEPTSIZ5 = crate::Reg<dieptsiz5::DIEPTSIZ5_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz5;
#[doc = "This register contains the DMA Address for the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma5::R), [`W`](diepdma5::W)."]
pub type DIEPDMA5 = crate::Reg<diepdma5::DIEPDMA5_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma5;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts5::R)."]
pub type DTXFSTS5 = crate::Reg<dtxfsts5::DTXFSTS5_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts5;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab5::R)."]
pub type DIEPDMAB5 = crate::Reg<diepdmab5::DIEPDMAB5_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 5 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab5;
#[doc = "This register is used to control the characteristics of Endpoint 6. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl6::R), [`W`](diepctl6::W)."]
pub type DIEPCTL6 = crate::Reg<diepctl6::DIEPCTL6_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 6. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl6;
#[doc = "This register contains the interrupts for the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint6::R), [`W`](diepint6::W)."]
pub type DIEPINT6 = crate::Reg<diepint6::DIEPINT6_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint6;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz6::R), [`W`](dieptsiz6::W)."]
pub type DIEPTSIZ6 = crate::Reg<dieptsiz6::DIEPTSIZ6_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz6;
#[doc = "This register contains the DMA Address for the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma6::R), [`W`](diepdma6::W)."]
pub type DIEPDMA6 = crate::Reg<diepdma6::DIEPDMA6_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma6;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts6::R)."]
pub type DTXFSTS6 = crate::Reg<dtxfsts6::DTXFSTS6_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts6;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab6::R)."]
pub type DIEPDMAB6 = crate::Reg<diepdmab6::DIEPDMAB6_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 6 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab6;
#[doc = "This register is used to control the characteristics of Endpoint 7. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl7::R), [`W`](diepctl7::W)."]
pub type DIEPCTL7 = crate::Reg<diepctl7::DIEPCTL7_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 7. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl7;
#[doc = "This register contains the interrupts for the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint7::R), [`W`](diepint7::W)."]
pub type DIEPINT7 = crate::Reg<diepint7::DIEPINT7_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint7;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz7::R), [`W`](dieptsiz7::W)."]
pub type DIEPTSIZ7 = crate::Reg<dieptsiz7::DIEPTSIZ7_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz7;
#[doc = "This register contains the DMA Address for the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma7::R), [`W`](diepdma7::W)."]
pub type DIEPDMA7 = crate::Reg<diepdma7::DIEPDMA7_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma7;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts7::R)."]
pub type DTXFSTS7 = crate::Reg<dtxfsts7::DTXFSTS7_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts7;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab7::R)."]
pub type DIEPDMAB7 = crate::Reg<diepdmab7::DIEPDMAB7_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 7 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab7;
#[doc = "This register is used to control the characteristics of Endpoint 8. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl8::R), [`W`](diepctl8::W)."]
pub type DIEPCTL8 = crate::Reg<diepctl8::DIEPCTL8_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 8. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl8;
#[doc = "This register contains the interrupts for the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint8::R), [`W`](diepint8::W)."]
pub type DIEPINT8 = crate::Reg<diepint8::DIEPINT8_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint8;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz8::R), [`W`](dieptsiz8::W)."]
pub type DIEPTSIZ8 = crate::Reg<dieptsiz8::DIEPTSIZ8_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz8;
#[doc = "This register contains the DMA Address for the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma8::R), [`W`](diepdma8::W)."]
pub type DIEPDMA8 = crate::Reg<diepdma8::DIEPDMA8_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma8;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts8::R)."]
pub type DTXFSTS8 = crate::Reg<dtxfsts8::DTXFSTS8_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts8;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab8::R)."]
pub type DIEPDMAB8 = crate::Reg<diepdmab8::DIEPDMAB8_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 8 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab8;
#[doc = "This register is used to control the characteristics of Endpoint 9. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl9::R), [`W`](diepctl9::W)."]
pub type DIEPCTL9 = crate::Reg<diepctl9::DIEPCTL9_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 9. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl9;
#[doc = "This register contains the interrupts for the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint9::R), [`W`](diepint9::W)."]
pub type DIEPINT9 = crate::Reg<diepint9::DIEPINT9_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint9;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz9::R), [`W`](dieptsiz9::W)."]
pub type DIEPTSIZ9 = crate::Reg<dieptsiz9::DIEPTSIZ9_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz9;
#[doc = "This register contains the DMA Address for the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma9::R), [`W`](diepdma9::W)."]
pub type DIEPDMA9 = crate::Reg<diepdma9::DIEPDMA9_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma9;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts9::R)."]
pub type DTXFSTS9 = crate::Reg<dtxfsts9::DTXFSTS9_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts9;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab9::R)."]
pub type DIEPDMAB9 = crate::Reg<diepdmab9::DIEPDMAB9_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 9 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab9;
#[doc = "This register is used to control the characteristics of Endpoint 10. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl10::R), [`W`](diepctl10::W)."]
pub type DIEPCTL10 = crate::Reg<diepctl10::DIEPCTL10_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 10. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl10;
#[doc = "This register contains the interrupts for the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint10::R), [`W`](diepint10::W)."]
pub type DIEPINT10 = crate::Reg<diepint10::DIEPINT10_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint10;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz10::R), [`W`](dieptsiz10::W)."]
pub type DIEPTSIZ10 = crate::Reg<dieptsiz10::DIEPTSIZ10_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz10;
#[doc = "This register contains the DMA Address for the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma10::R), [`W`](diepdma10::W)."]
pub type DIEPDMA10 = crate::Reg<diepdma10::DIEPDMA10_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma10;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts10::R)."]
pub type DTXFSTS10 = crate::Reg<dtxfsts10::DTXFSTS10_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts10;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab10::R)."]
pub type DIEPDMAB10 = crate::Reg<diepdmab10::DIEPDMAB10_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 10 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab10;
#[doc = "This register is used to control the characteristics of Endpoint 11. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl11::R), [`W`](diepctl11::W)."]
pub type DIEPCTL11 = crate::Reg<diepctl11::DIEPCTL11_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 11. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl11;
#[doc = "This register contains the interrupts for the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint11::R), [`W`](diepint11::W)."]
pub type DIEPINT11 = crate::Reg<diepint11::DIEPINT11_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint11;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz11::R), [`W`](dieptsiz11::W)."]
pub type DIEPTSIZ11 = crate::Reg<dieptsiz11::DIEPTSIZ11_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz11;
#[doc = "This register contains the DMA Address for the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma11::R), [`W`](diepdma11::W)."]
pub type DIEPDMA11 = crate::Reg<diepdma11::DIEPDMA11_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma11;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts11::R)."]
pub type DTXFSTS11 = crate::Reg<dtxfsts11::DTXFSTS11_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts11;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab11::R)."]
pub type DIEPDMAB11 = crate::Reg<diepdmab11::DIEPDMAB11_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 11 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab11;
#[doc = "This register is used to control the characteristics of Endpoint 12. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl12::R), [`W`](diepctl12::W)."]
pub type DIEPCTL12 = crate::Reg<diepctl12::DIEPCTL12_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 12. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl12;
#[doc = "This register contains the interrupts for the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint12::R), [`W`](diepint12::W)."]
pub type DIEPINT12 = crate::Reg<diepint12::DIEPINT12_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint12;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz12::R), [`W`](dieptsiz12::W)."]
pub type DIEPTSIZ12 = crate::Reg<dieptsiz12::DIEPTSIZ12_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz12;
#[doc = "This register contains the DMA Address for the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma12::R), [`W`](diepdma12::W)."]
pub type DIEPDMA12 = crate::Reg<diepdma12::DIEPDMA12_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma12;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts12::R)."]
pub type DTXFSTS12 = crate::Reg<dtxfsts12::DTXFSTS12_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts12;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab12::R)."]
pub type DIEPDMAB12 = crate::Reg<diepdmab12::DIEPDMAB12_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 12 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab12;
#[doc = "This register is used to control the characteristics of Endpoint 13. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl13::R), [`W`](diepctl13::W)."]
pub type DIEPCTL13 = crate::Reg<diepctl13::DIEPCTL13_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 13. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl13;
#[doc = "This register contains the interrupts for the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint13::R), [`W`](diepint13::W)."]
pub type DIEPINT13 = crate::Reg<diepint13::DIEPINT13_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint13;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz13::R), [`W`](dieptsiz13::W)."]
pub type DIEPTSIZ13 = crate::Reg<dieptsiz13::DIEPTSIZ13_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz13;
#[doc = "This register contains the DMA Address for the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma13::R), [`W`](diepdma13::W)."]
pub type DIEPDMA13 = crate::Reg<diepdma13::DIEPDMA13_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma13;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts13::R)."]
pub type DTXFSTS13 = crate::Reg<dtxfsts13::DTXFSTS13_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts13;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab13::R)."]
pub type DIEPDMAB13 = crate::Reg<diepdmab13::DIEPDMAB13_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 13 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab13;
#[doc = "This register is used to control the characteristics of Endpoint 14. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl14::R), [`W`](diepctl14::W)."]
pub type DIEPCTL14 = crate::Reg<diepctl14::DIEPCTL14_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 14. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl14;
#[doc = "This register contains the interrupts for the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint14::R), [`W`](diepint14::W)."]
pub type DIEPINT14 = crate::Reg<diepint14::DIEPINT14_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint14;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz14::R), [`W`](dieptsiz14::W)."]
pub type DIEPTSIZ14 = crate::Reg<dieptsiz14::DIEPTSIZ14_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz14;
#[doc = "This register contains the DMA Address for the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma14::R), [`W`](diepdma14::W)."]
pub type DIEPDMA14 = crate::Reg<diepdma14::DIEPDMA14_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma14;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts14::R)."]
pub type DTXFSTS14 = crate::Reg<dtxfsts14::DTXFSTS14_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts14;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab14::R)."]
pub type DIEPDMAB14 = crate::Reg<diepdmab14::DIEPDMAB14_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 14 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab14;
#[doc = "This register is used to control the characteristics of Endpoint 15. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl15::R), [`W`](diepctl15::W)."]
pub type DIEPCTL15 = crate::Reg<diepctl15::DIEPCTL15_SPEC>;
#[doc = "This register is used to control the characteristics of Endpoint 15. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl15;
#[doc = "This register contains the interrupts for the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint15::R), [`W`](diepint15::W)."]
pub type DIEPINT15 = crate::Reg<diepint15::DIEPINT15_SPEC>;
#[doc = "This register contains the interrupts for the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint15;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz15::R), [`W`](dieptsiz15::W)."]
pub type DIEPTSIZ15 = crate::Reg<dieptsiz15::DIEPTSIZ15_SPEC>;
#[doc = "This register reflects the Transfer Size of the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz15;
#[doc = "This register contains the DMA Address for the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma15::R), [`W`](diepdma15::W)."]
pub type DIEPDMA15 = crate::Reg<diepdma15::DIEPDMA15_SPEC>;
#[doc = "This register contains the DMA Address for the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma15;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0400`. Fields: [`R`](dtxfsts15::R)."]
pub type DTXFSTS15 = crate::Reg<dtxfsts15::DTXFSTS15_SPEC>;
#[doc = "This register reflects the status of the IN Endpoint Transmit FIFO Status Register 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts15;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab15::R)."]
pub type DIEPDMAB15 = crate::Reg<diepdmab15::DIEPDMAB15_SPEC>;
#[doc = "This register contains the DMA Buffer Address of the IN Endpoint 15 of the Device controller. Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab15;
#[doc = "This register is used to control the characteristics of the OUT Endpoint 0 of the Device controller.\n\nRead-write, reset value `0x8000`. Fields: [`R`](doepctl0::R), [`W`](doepctl0::W)."]
pub type DOEPCTL0 = crate::Reg<doepctl0::DOEPCTL0_SPEC>;
#[doc = "This register is used to control the characteristics of the OUT Endpoint 0 of the Device controller."]
pub mod doepctl0;
#[doc = "This register contains the interrupts for the OUT Endpoint 0 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint0::R), [`W`](doepint0::W)."]
pub type DOEPINT0 = crate::Reg<doepint0::DOEPINT0_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 0 of the Device controller."]
pub mod doepint0;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 0 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz0::R), [`W`](doeptsiz0::W)."]
pub type DOEPTSIZ0 = crate::Reg<doeptsiz0::DOEPTSIZ0_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 0 of the Device controller."]
pub mod doeptsiz0;
#[doc = "This register contains the DMA Address for the OUT Endpoint 0 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma0::R), [`W`](doepdma0::W)."]
pub type DOEPDMA0 = crate::Reg<doepdma0::DOEPDMA0_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 0 of the Device controller."]
pub mod doepdma0;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 0 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab0::R)."]
pub type DOEPDMAB0 = crate::Reg<doepdmab0::DOEPDMAB0_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 0 of the Device controller."]
pub mod doepdmab0;
#[doc = "This register is used to control the characteristics of OUT Endpoint 1 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl1::R), [`W`](doepctl1::W)."]
pub type DOEPCTL1 = crate::Reg<doepctl1::DOEPCTL1_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 1 of the Device controller."]
pub mod doepctl1;
#[doc = "This register contains the interrupts for the OUT Endpoint 1 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint1::R), [`W`](doepint1::W)."]
pub type DOEPINT1 = crate::Reg<doepint1::DOEPINT1_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 1 of the Device controller."]
pub mod doepint1;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 1 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz1::R), [`W`](doeptsiz1::W)."]
pub type DOEPTSIZ1 = crate::Reg<doeptsiz1::DOEPTSIZ1_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 1 of the Device controller."]
pub mod doeptsiz1;
#[doc = "This register contains the DMA Address for the OUT Endpoint 1 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma1::R), [`W`](doepdma1::W)."]
pub type DOEPDMA1 = crate::Reg<doepdma1::DOEPDMA1_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 1 of the Device controller."]
pub mod doepdma1;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 1 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab1::R)."]
pub type DOEPDMAB1 = crate::Reg<doepdmab1::DOEPDMAB1_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 1 of the Device controller."]
pub mod doepdmab1;
#[doc = "This register is used to control the characteristics of OUT Endpoint 2 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl2::R), [`W`](doepctl2::W)."]
pub type DOEPCTL2 = crate::Reg<doepctl2::DOEPCTL2_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 2 of the Device controller."]
pub mod doepctl2;
#[doc = "This register contains the interrupts for the OUT Endpoint 2 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint2::R), [`W`](doepint2::W)."]
pub type DOEPINT2 = crate::Reg<doepint2::DOEPINT2_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 2 of the Device controller."]
pub mod doepint2;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 2 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz2::R), [`W`](doeptsiz2::W)."]
pub type DOEPTSIZ2 = crate::Reg<doeptsiz2::DOEPTSIZ2_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 2 of the Device controller."]
pub mod doeptsiz2;
#[doc = "This register contains the DMA Address for the OUT Endpoint 2 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma2::R), [`W`](doepdma2::W)."]
pub type DOEPDMA2 = crate::Reg<doepdma2::DOEPDMA2_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 2 of the Device controller."]
pub mod doepdma2;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 2 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab2::R)."]
pub type DOEPDMAB2 = crate::Reg<doepdmab2::DOEPDMAB2_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 2 of the Device controller."]
pub mod doepdmab2;
#[doc = "This register is used to control the characteristics of OUT Endpoint 3 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl3::R), [`W`](doepctl3::W)."]
pub type DOEPCTL3 = crate::Reg<doepctl3::DOEPCTL3_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 3 of the Device controller."]
pub mod doepctl3;
#[doc = "This register contains the interrupts for the OUT Endpoint 3 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint3::R), [`W`](doepint3::W)."]
pub type DOEPINT3 = crate::Reg<doepint3::DOEPINT3_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 3 of the Device controller."]
pub mod doepint3;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 3 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz3::R), [`W`](doeptsiz3::W)."]
pub type DOEPTSIZ3 = crate::Reg<doeptsiz3::DOEPTSIZ3_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 3 of the Device controller."]
pub mod doeptsiz3;
#[doc = "This register contains the DMA Address for the OUT Endpoint 3 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma3::R), [`W`](doepdma3::W)."]
pub type DOEPDMA3 = crate::Reg<doepdma3::DOEPDMA3_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 3 of the Device controller."]
pub mod doepdma3;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 3 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab3::R)."]
pub type DOEPDMAB3 = crate::Reg<doepdmab3::DOEPDMAB3_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 3 of the Device controller."]
pub mod doepdmab3;
#[doc = "This register is used to control the characteristics of OUT Endpoint 4 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl4::R), [`W`](doepctl4::W)."]
pub type DOEPCTL4 = crate::Reg<doepctl4::DOEPCTL4_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 4 of the Device controller."]
pub mod doepctl4;
#[doc = "This register contains the interrupts for the OUT Endpoint 4 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint4::R), [`W`](doepint4::W)."]
pub type DOEPINT4 = crate::Reg<doepint4::DOEPINT4_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 4 of the Device controller."]
pub mod doepint4;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 4 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz4::R), [`W`](doeptsiz4::W)."]
pub type DOEPTSIZ4 = crate::Reg<doeptsiz4::DOEPTSIZ4_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 4 of the Device controller."]
pub mod doeptsiz4;
#[doc = "This register contains the DMA Address for the OUT Endpoint 4 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma4::R), [`W`](doepdma4::W)."]
pub type DOEPDMA4 = crate::Reg<doepdma4::DOEPDMA4_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 4 of the Device controller."]
pub mod doepdma4;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 4 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab4::R)."]
pub type DOEPDMAB4 = crate::Reg<doepdmab4::DOEPDMAB4_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 4 of the Device controller."]
pub mod doepdmab4;
#[doc = "This register is used to control the characteristics of OUT Endpoint 5 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl5::R), [`W`](doepctl5::W)."]
pub type DOEPCTL5 = crate::Reg<doepctl5::DOEPCTL5_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 5 of the Device controller."]
pub mod doepctl5;
#[doc = "This register contains the interrupts for the OUT Endpoint 5 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint5::R), [`W`](doepint5::W)."]
pub type DOEPINT5 = crate::Reg<doepint5::DOEPINT5_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 5 of the Device controller."]
pub mod doepint5;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 5 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz5::R), [`W`](doeptsiz5::W)."]
pub type DOEPTSIZ5 = crate::Reg<doeptsiz5::DOEPTSIZ5_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 5 of the Device controller."]
pub mod doeptsiz5;
#[doc = "This register contains the DMA Address for the OUT Endpoint 5 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma5::R), [`W`](doepdma5::W)."]
pub type DOEPDMA5 = crate::Reg<doepdma5::DOEPDMA5_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 5 of the Device controller."]
pub mod doepdma5;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 5 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab5::R)."]
pub type DOEPDMAB5 = crate::Reg<doepdmab5::DOEPDMAB5_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 5 of the Device controller."]
pub mod doepdmab5;
#[doc = "This register is used to control the characteristics of OUT Endpoint 6 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl6::R), [`W`](doepctl6::W)."]
pub type DOEPCTL6 = crate::Reg<doepctl6::DOEPCTL6_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 6 of the Device controller."]
pub mod doepctl6;
#[doc = "This register contains the interrupts for the OUT Endpoint 6 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint6::R), [`W`](doepint6::W)."]
pub type DOEPINT6 = crate::Reg<doepint6::DOEPINT6_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 6 of the Device controller."]
pub mod doepint6;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 6 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz6::R), [`W`](doeptsiz6::W)."]
pub type DOEPTSIZ6 = crate::Reg<doeptsiz6::DOEPTSIZ6_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 6 of the Device controller."]
pub mod doeptsiz6;
#[doc = "This register contains the DMA Address for the OUT Endpoint 6 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma6::R), [`W`](doepdma6::W)."]
pub type DOEPDMA6 = crate::Reg<doepdma6::DOEPDMA6_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 6 of the Device controller."]
pub mod doepdma6;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 6 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab6::R)."]
pub type DOEPDMAB6 = crate::Reg<doepdmab6::DOEPDMAB6_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 6 of the Device controller."]
pub mod doepdmab6;
#[doc = "This register is used to control the characteristics of OUT Endpoint 7 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl7::R), [`W`](doepctl7::W)."]
pub type DOEPCTL7 = crate::Reg<doepctl7::DOEPCTL7_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 7 of the Device controller."]
pub mod doepctl7;
#[doc = "This register contains the interrupts for the OUT Endpoint 7 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint7::R), [`W`](doepint7::W)."]
pub type DOEPINT7 = crate::Reg<doepint7::DOEPINT7_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 7 of the Device controller."]
pub mod doepint7;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 7 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz7::R), [`W`](doeptsiz7::W)."]
pub type DOEPTSIZ7 = crate::Reg<doeptsiz7::DOEPTSIZ7_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 7 of the Device controller."]
pub mod doeptsiz7;
#[doc = "This register contains the DMA Address for the OUT Endpoint 7 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma7::R), [`W`](doepdma7::W)."]
pub type DOEPDMA7 = crate::Reg<doepdma7::DOEPDMA7_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 7 of the Device controller."]
pub mod doepdma7;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 7 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab7::R)."]
pub type DOEPDMAB7 = crate::Reg<doepdmab7::DOEPDMAB7_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 7 of the Device controller."]
pub mod doepdmab7;
#[doc = "This register is used to control the characteristics of OUT Endpoint 8 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl8::R), [`W`](doepctl8::W)."]
pub type DOEPCTL8 = crate::Reg<doepctl8::DOEPCTL8_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 8 of the Device controller."]
pub mod doepctl8;
#[doc = "This register contains the interrupts for the OUT Endpoint 8 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint8::R), [`W`](doepint8::W)."]
pub type DOEPINT8 = crate::Reg<doepint8::DOEPINT8_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 8 of the Device controller."]
pub mod doepint8;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 8 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz8::R), [`W`](doeptsiz8::W)."]
pub type DOEPTSIZ8 = crate::Reg<doeptsiz8::DOEPTSIZ8_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 8 of the Device controller."]
pub mod doeptsiz8;
#[doc = "This register contains the DMA Address for the OUT Endpoint 8 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma8::R), [`W`](doepdma8::W)."]
pub type DOEPDMA8 = crate::Reg<doepdma8::DOEPDMA8_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 8 of the Device controller."]
pub mod doepdma8;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 8 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab8::R)."]
pub type DOEPDMAB8 = crate::Reg<doepdmab8::DOEPDMAB8_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 8 of the Device controller."]
pub mod doepdmab8;
#[doc = "This register is used to control the characteristics of OUT Endpoint 9 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl9::R), [`W`](doepctl9::W)."]
pub type DOEPCTL9 = crate::Reg<doepctl9::DOEPCTL9_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 9 of the Device controller."]
pub mod doepctl9;
#[doc = "This register contains the interrupts for the OUT Endpoint 9 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint9::R), [`W`](doepint9::W)."]
pub type DOEPINT9 = crate::Reg<doepint9::DOEPINT9_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 9 of the Device controller."]
pub mod doepint9;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 9 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz9::R), [`W`](doeptsiz9::W)."]
pub type DOEPTSIZ9 = crate::Reg<doeptsiz9::DOEPTSIZ9_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 9 of the Device controller."]
pub mod doeptsiz9;
#[doc = "This register contains the DMA Address for the OUT Endpoint 9 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma9::R), [`W`](doepdma9::W)."]
pub type DOEPDMA9 = crate::Reg<doepdma9::DOEPDMA9_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 9 of the Device controller."]
pub mod doepdma9;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 9 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab9::R)."]
pub type DOEPDMAB9 = crate::Reg<doepdmab9::DOEPDMAB9_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 9 of the Device controller."]
pub mod doepdmab9;
#[doc = "This register is used to control the characteristics of OUT Endpoint 10 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl10::R), [`W`](doepctl10::W)."]
pub type DOEPCTL10 = crate::Reg<doepctl10::DOEPCTL10_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 10 of the Device controller."]
pub mod doepctl10;
#[doc = "This register contains the interrupts for the OUT Endpoint 10 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint10::R), [`W`](doepint10::W)."]
pub type DOEPINT10 = crate::Reg<doepint10::DOEPINT10_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 10 of the Device controller."]
pub mod doepint10;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 10 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz10::R), [`W`](doeptsiz10::W)."]
pub type DOEPTSIZ10 = crate::Reg<doeptsiz10::DOEPTSIZ10_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 10 of the Device controller."]
pub mod doeptsiz10;
#[doc = "This register contains the DMA Address for the OUT Endpoint 10 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma10::R), [`W`](doepdma10::W)."]
pub type DOEPDMA10 = crate::Reg<doepdma10::DOEPDMA10_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 10 of the Device controller."]
pub mod doepdma10;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 10 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab10::R)."]
pub type DOEPDMAB10 = crate::Reg<doepdmab10::DOEPDMAB10_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 10 of the Device controller."]
pub mod doepdmab10;
#[doc = "This register is used to control the characteristics of OUT Endpoint 11 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl11::R), [`W`](doepctl11::W)."]
pub type DOEPCTL11 = crate::Reg<doepctl11::DOEPCTL11_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 11 of the Device controller."]
pub mod doepctl11;
#[doc = "This register contains the interrupts for the OUT Endpoint 11 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint11::R), [`W`](doepint11::W)."]
pub type DOEPINT11 = crate::Reg<doepint11::DOEPINT11_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 11 of the Device controller."]
pub mod doepint11;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 11 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz11::R), [`W`](doeptsiz11::W)."]
pub type DOEPTSIZ11 = crate::Reg<doeptsiz11::DOEPTSIZ11_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 11 of the Device controller."]
pub mod doeptsiz11;
#[doc = "This register contains the DMA Address for the OUT Endpoint 11 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma11::R), [`W`](doepdma11::W)."]
pub type DOEPDMA11 = crate::Reg<doepdma11::DOEPDMA11_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 11 of the Device controller."]
pub mod doepdma11;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 11 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab11::R)."]
pub type DOEPDMAB11 = crate::Reg<doepdmab11::DOEPDMAB11_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 11 of the Device controller."]
pub mod doepdmab11;
#[doc = "This register is used to control the characteristics of OUT Endpoint 12 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl12::R), [`W`](doepctl12::W)."]
pub type DOEPCTL12 = crate::Reg<doepctl12::DOEPCTL12_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 12 of the Device controller."]
pub mod doepctl12;
#[doc = "This register contains the interrupts for the OUT Endpoint 12 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint12::R), [`W`](doepint12::W)."]
pub type DOEPINT12 = crate::Reg<doepint12::DOEPINT12_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 12 of the Device controller."]
pub mod doepint12;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 12 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz12::R), [`W`](doeptsiz12::W)."]
pub type DOEPTSIZ12 = crate::Reg<doeptsiz12::DOEPTSIZ12_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 12 of the Device controller."]
pub mod doeptsiz12;
#[doc = "This register contains the DMA Address for the OUT Endpoint 12 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma12::R), [`W`](doepdma12::W)."]
pub type DOEPDMA12 = crate::Reg<doepdma12::DOEPDMA12_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 12 of the Device controller."]
pub mod doepdma12;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 12 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab12::R)."]
pub type DOEPDMAB12 = crate::Reg<doepdmab12::DOEPDMAB12_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 12 of the Device controller."]
pub mod doepdmab12;
#[doc = "This register is used to control the characteristics of OUT Endpoint 13 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl13::R), [`W`](doepctl13::W)."]
pub type DOEPCTL13 = crate::Reg<doepctl13::DOEPCTL13_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 13 of the Device controller."]
pub mod doepctl13;
#[doc = "This register contains the interrupts for the OUT Endpoint 13 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint13::R), [`W`](doepint13::W)."]
pub type DOEPINT13 = crate::Reg<doepint13::DOEPINT13_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 13 of the Device controller."]
pub mod doepint13;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 13 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz13::R), [`W`](doeptsiz13::W)."]
pub type DOEPTSIZ13 = crate::Reg<doeptsiz13::DOEPTSIZ13_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 13 of the Device controller."]
pub mod doeptsiz13;
#[doc = "This register contains the DMA Address for the OUT Endpoint 13 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma13::R), [`W`](doepdma13::W)."]
pub type DOEPDMA13 = crate::Reg<doepdma13::DOEPDMA13_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 13 of the Device controller."]
pub mod doepdma13;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 13 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab13::R)."]
pub type DOEPDMAB13 = crate::Reg<doepdmab13::DOEPDMAB13_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 13 of the Device controller."]
pub mod doepdmab13;
#[doc = "This register is used to control the characteristics of OUT Endpoint 14 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl14::R), [`W`](doepctl14::W)."]
pub type DOEPCTL14 = crate::Reg<doepctl14::DOEPCTL14_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 14 of the Device controller."]
pub mod doepctl14;
#[doc = "This register contains the interrupts for the OUT Endpoint 14 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint14::R), [`W`](doepint14::W)."]
pub type DOEPINT14 = crate::Reg<doepint14::DOEPINT14_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 14 of the Device controller."]
pub mod doepint14;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 14 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz14::R), [`W`](doeptsiz14::W)."]
pub type DOEPTSIZ14 = crate::Reg<doeptsiz14::DOEPTSIZ14_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 14 of the Device controller."]
pub mod doeptsiz14;
#[doc = "This register contains the DMA Address for the OUT Endpoint 14 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma14::R), [`W`](doepdma14::W)."]
pub type DOEPDMA14 = crate::Reg<doepdma14::DOEPDMA14_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 14 of the Device controller."]
pub mod doepdma14;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 14 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab14::R)."]
pub type DOEPDMAB14 = crate::Reg<doepdmab14::DOEPDMAB14_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 14 of the Device controller."]
pub mod doepdmab14;
#[doc = "This register is used to control the characteristics of OUT Endpoint 15 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepctl15::R), [`W`](doepctl15::W)."]
pub type DOEPCTL15 = crate::Reg<doepctl15::DOEPCTL15_SPEC>;
#[doc = "This register is used to control the characteristics of OUT Endpoint 15 of the Device controller."]
pub mod doepctl15;
#[doc = "This register contains the interrupts for the OUT Endpoint 15 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepint15::R), [`W`](doepint15::W)."]
pub type DOEPINT15 = crate::Reg<doepint15::DOEPINT15_SPEC>;
#[doc = "This register contains the interrupts for the OUT Endpoint 15 of the Device controller."]
pub mod doepint15;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 15 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz15::R), [`W`](doeptsiz15::W)."]
pub type DOEPTSIZ15 = crate::Reg<doeptsiz15::DOEPTSIZ15_SPEC>;
#[doc = "This register contains the Transfer Size for the OUT Endpoint 15 of the Device controller."]
pub mod doeptsiz15;
#[doc = "This register contains the DMA Address for the OUT Endpoint 15 of the Device controller.\n\nRead-write, reset value `0`. Fields: [`R`](doepdma15::R), [`W`](doepdma15::W)."]
pub type DOEPDMA15 = crate::Reg<doepdma15::DOEPDMA15_SPEC>;
#[doc = "This register contains the DMA Address for the OUT Endpoint 15 of the Device controller."]
pub mod doepdma15;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 15 of the Device controller.\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab15::R)."]
pub type DOEPDMAB15 = crate::Reg<doepdmab15::DOEPDMAB15_SPEC>;
#[doc = "This register contains the DMA Buffer Address for the OUT Endpoint 15 of the Device controller."]
pub mod doepdmab15;
#[doc = "This register is used to control the Power and Clock Gating characteristics of the controller.\n\nRead-write, reset value `0`. Fields: [`R`](pcgcctl::R), [`W`](pcgcctl::W)."]
pub type PCGCCTL = crate::Reg<pcgcctl::PCGCCTL_SPEC>;
#[doc = "This register is used to control the Power and Clock Gating characteristics of the controller."]
pub mod pcgcctl;
#[doc = "This register is used to disable STAR fixes added in the controller. The application can set the register fields to operate with the functionality before the fix was done.\n\nRead-write, reset value `0x2200`. Fields: [`R`](gstarfxdis::R), [`W`](gstarfxdis::W)."]
pub type GSTARFXDIS = crate::Reg<gstarfxdis::GSTARFXDIS_SPEC>;
#[doc = "This register is used to disable STAR fixes added in the controller. The application can set the register fields to operate with the functionality before the fix was done."]
pub mod gstarfxdis;
