================================================================================
# Protocol: Layout
================================================================================

**Framework**: SwiftUI
**Availability**: iOS 16.0, iPadOS 16.0, Mac Catalyst 16.0, macOS 13.0, tvOS 16.0, visionOS 1.0, watchOS 9.0

A type that defines the geometry of a collection of views.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS
```swift
@preconcurrency protocol Layout : Sendable, Animatable
```

## Overview

You traditionally arrange views in your app’s user interface using built-in layout containers like HStack and Grid. If you need more complex layout behavior, you can define a custom layout container by creating a type that conforms to the `Layout` protocol and implementing its required methods:

- sizeThatFits(proposal:subviews:cache:) reports the size of the composite layout view.
- placeSubviews(in:proposal:subviews:cache:) assigns positions to the container’s subviews.

You can define a basic layout type with only these two methods:

```swift
struct BasicVStack: Layout {
    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        // Calculate and return the size of the layout container.
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        // Tell each subview where to appear.
    }
}
```

Use your layout the same way you use a built-in layout container, by providing a ViewBuilder with the list of subviews to arrange:

```swift
BasicVStack {
    Text("A Subview")
    Text("Another Subview")
}
```

### Support additional behaviors

You can optionally implement other protocol methods and properties to provide more layout container features:

- Define explicit horizontal and vertical layout guides for the container by implementing explicitAlignment(of:in:proposal:subviews:cache:) for each dimension.
- Establish the preferred spacing around the container by implementing spacing(subviews:cache:).
- Indicate the axis of orientation for a container that has characteristics of a stack by implementing the layoutProperties static property.
- Create and manage a cache to store computed values across different layout protocol calls by implementing makeCache(subviews:).

The protocol provides default implementations for these symbols if you don’t implement them. See each method or property for details.

### Add input parameters

You can define parameters as inputs to the layout, like you might for a View:

```swift
struct BasicVStack: Layout {
    var alignment: HorizontalAlignment

    // ...
}
```

Set the parameters at the point where you instantiate the layout:

```swift
BasicVStack(alignment: .leading) {
    // ...
}
```

If the layout provides default values for its parameters, you can omit the parameters at the call site, but you might need to keep the parentheses after the name of the layout, depending on how you specify the defaults. For example, suppose you set a default alignment for the basic stack in the parameter declaration:

```swift
struct BasicVStack: Layout {
    var alignment: HorizontalAlignment = .center

    // ...
}
```

To instantiate this layout using the default center alignment, you don’t have to specify the alignment value, but you do need to add empty parentheses:

```swift
BasicVStack() {
    // ...
}
```

The Swift compiler requires the parentheses in this case because of how the layout protocol implements this call site syntax. Specifically, the layout’s callAsFunction(_:) method looks for an initializer with exactly zero input arguments when you omit the parentheses from the call site. You can enable the simpler call site for a layout that doesn’t have an implicit initializer of this type by explicitly defining one:

```swift
init() {
    self.alignment = .center
}
```

For information about Swift initializers, see Initialization.html in *The Swift Programming Language*.

### Interact with subviews through their proxies

To perform layout, you need information about all of its subviews, which are the views that your container arranges. While your layout can’t interact directly with its subviews, it can access a set of subview proxies through the Subviews collection that each protocol method receives as an input parameter. That type is an alias for the LayoutSubviews collection type, which in turn contains LayoutSubview instances that are the subview proxies.

You can get information about each subview from its proxy, like its dimensions and spacing preferences. This enables you to measure subviews before you commit to placing them. You also assign a position to each subview by calling its proxy’s place(at:anchor:proposal:) method. Call the method on each subview from within your implementation of the layout’s placeSubviews(in:proposal:subviews:cache:) method.

### Access layout values

Views have layout values that you set with view modifiers. Layout containers can choose to condition their behavior accordingly. For example, a built-in HStack allocates space to its subviews based in part on the priorities that you set with the layoutPriority(_:) view modifier. Your layout container accesses this value for a subview by reading the proxy’s priority property.

You can also create custom layout values by creating a layout key. Set a value on a view with the layoutValue(key:value:) view modifier. Read the corresponding value from the subview’s proxy using the key as an index on the subview. For more information about creating, setting, and accessing custom layout values, see LayoutValueKey.

## Topics

### Sizing the container and placing subviews

- `func sizeThatFits(proposal: ProposedViewSize, subviews: Self.Subviews, cache: inout Self.Cache) -> CGSize`
  Returns the size of the composite view, given a proposed size and the view’s subviews.

- `func placeSubviews(in: CGRect, proposal: ProposedViewSize, subviews: Self.Subviews, cache: inout Self.Cache)`
  Assigns positions to each of the layout’s subviews.

- `typealias Subviews`
  A collection of proxies for the subviews of a layout view.

### Reporting layout container characteristics

- `func explicitAlignment(of:in:proposal:subviews:cache:)`
  Returns the position of the specified horizontal alignment guide along the x axis.

- `func spacing(subviews: Self.Subviews, cache: inout Self.Cache) -> ViewSpacing`
  Returns the preferred spacing values of the composite view.

- `static var layoutProperties: LayoutProperties`
  Properties of a layout container.

### Managing a cache

- `func makeCache(subviews: Self.Subviews) -> Self.Cache`
  Creates and initializes a cache for a layout instance.

- `func updateCache(inout Self.Cache, subviews: Self.Subviews)`
  Updates the layout’s cache when something changes.

- `associatedtype Cache = Void`
  Cached values associated with the layout instance.

### Supporting types

- `func callAsFunction<V>(() -> V) -> some View`
  Combines the specified views into a single composite view using the layout algorithms of the custom layout container.

### Instance Methods

- `func depthAlignment(DepthAlignment) -> some Layout`
  Sets the depth alignment for this layout.

- `func depthAlignment<Content>(DepthAlignment, content: () -> Content) -> some View`
  Creates a layout view with the specified depth alignment.

## Relationships

### Inherits From
- Animatable
- Sendable
- SendableMetatype

### Conforming Types
- AnyLayout
- GridLayout
- HStackLayout
- SpatialContainer
- VStackLayout
- ZStackLayout

## See Also

### Creating a custom layout container

- **Composing custom layouts with SwiftUI**: Arrange views in your app’s interface using layout tools that SwiftUI provides.
- **LayoutSubview**: A proxy that represents one subview of a layout.
- **LayoutSubviews**: A collection of proxy values that represent the subviews of a layout view.



================================================================================
# Instance Method: sizeThatFits(proposal:subviews:cache:)
================================================================================

**Framework**: SwiftUI
**Availability**: iOS 16.0, iPadOS 16.0, Mac Catalyst 16.0, macOS 13.0, tvOS 16.0, visionOS 1.0, watchOS 9.0

Returns the size of the composite view, given a proposed size and the view’s subviews.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS
```swift
func sizeThatFits(proposal: ProposedViewSize, subviews: Self.Subviews, cache: inout Self.Cache) -> CGSize
```

### Parameters

- **proposal**: A size proposal for the container. The container’s parent view that calls this method might call the method more than once with different proposals to learn more about the container’s flexibility before deciding which proposal to use for placement.
- **subviews**: A collection of proxies that represent the views that the container arranges. You can use the proxies in the collection to get information about the subviews as you determine how much space the container needs to display them.
- **cache**: Optional storage for calculated data that you can share among the methods of your custom layout container. See makeCache(subviews:) for details.

## Return Value

A size that indicates how much space the container needs to arrange its subviews.

## Discussion

Implement this method to tell your custom layout container’s parent view how much space the container needs for a set of subviews, given a size proposal. The parent might call this method more than once during a layout pass with different proposed sizes to test the flexibility of the container, using proposals like:

- The zero proposal; respond with the layout’s minimum size.
- The infinity proposal; respond with the layout’s maximum size.
- The unspecified proposal; respond with the layout’s ideal size.

The parent might also choose to test flexibility in one dimension at a time. For example, a horizontal stack might propose a fixed height and an infinite width, and then the same height with a zero width.

The following example calculates the size for a basic vertical stack that places views in a column, with no spacing between the views:

```swift
private struct BasicVStack: Layout {
    func sizeThatFits(
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) -> CGSize {
        subviews.reduce(CGSize.zero) { result, subview in
            let size = subview.sizeThatFits(.unspecified)
            return CGSize(
                width: max(result.width, size.width),
                height: result.height + size.height)
        }
    }

    // This layout also needs a placeSubviews() implementation.
}
```

The implementation asks each subview for its ideal size by calling the sizeThatFits(_:) method with an unspecified proposed size. It then reduces these values into a single size that represents the maximum subview width and the sum of subview heights. Because this example isn’t flexible, it ignores its size proposal input and always returns the same value for a given set of subviews.

SwiftUI views choose their own size, so the layout engine always uses a value that you return from this method as the actual size of the composite view. That size factors into the construction of the `bounds` input to the placeSubviews(in:proposal:subviews:cache:) method.

## See Also

### Sizing the container and placing subviews

- **placeSubviews(in:proposal:subviews:cache:)**: Assigns positions to each of the layout’s subviews.
- **Layout.Subviews**: A collection of proxies for the subviews of a layout view.



================================================================================
# Instance Method: placeSubviews(in:proposal:subviews:cache:)
================================================================================

**Framework**: SwiftUI
**Availability**: iOS 16.0, iPadOS 16.0, Mac Catalyst 16.0, macOS 13.0, tvOS 16.0, visionOS 1.0, watchOS 9.0

Assigns positions to each of the layout’s subviews.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS
```swift
func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Self.Subviews, cache: inout Self.Cache)
```

### Parameters

- **bounds**: The region that the container view’s parent allocates to the container view, specified in the parent’s coordinate space. Place all the container’s subviews within the region. The size of this region matches a size that your container previously returned from a call to the sizeThatFits(proposal:subviews:cache:) method.
- **proposal**: The size proposal from which the container generated the size that the parent used to create the `bounds` parameter. The parent might propose more than one size before calling the placement method, but it always uses one of the proposals and the corresponding returned size when placing the container.
- **subviews**: A collection of proxies that represent the views that the container arranges. Use the proxies in the collection to get information about the subviews and to tell the subviews where to appear.
- **cache**: Optional storage for calculated data that you can share among the methods of your custom layout container. See makeCache(subviews:) for details.

## Discussion

SwiftUI calls your implementation of this method to tell your custom layout container to place its subviews. From this method, call the place(at:anchor:proposal:) method on each element in `subviews` to tell the subviews where to appear in the user interface.

For example, you can create a basic vertical stack that places views in a column, with views horizontally aligned on their leading edge:

```swift
struct BasicVStack: Layout {
    func placeSubviews(
        in bounds: CGRect,
        proposal: ProposedViewSize,
        subviews: Subviews,
        cache: inout ()
    ) {
        var point = bounds.origin
        for subview in subviews {
            subview.place(at: point, anchor: .topLeading, proposal: .unspecified)
            point.y += subview.dimensions(in: .unspecified).height
        }
    }

    // This layout also needs a sizeThatFits() implementation.
}
```

The example creates a placement point that starts at the origin of the specified `bounds` input and uses that to place the first subview. It then moves the point in the y dimension by the subview’s height, which it reads using the dimensions(in:) method. This prepares the point for the next iteration of the loop. All subview operations use an unspecified size proposal to indicate that subviews should use and report their ideal size.

A more complex layout container might add space between subviews according to their spacing preferences, or a fixed space based on input configuration. For example, you can extend the basic vertical stack’s placement method to calculate the preferred distances between adjacent subviews and store the results in an array:

```swift
let spacing: [CGFloat] = subviews.indices.dropLast().map { index in
    subviews[index].spacing.distance(
        to: subviews[index + 1].spacing,
        along: .vertical)
}
```

The spacing’s distance(to:along:) method considers the preferences of adjacent views on the edge where they meet. It returns the smallest distance that satisfies both views’ preferences for the given edge. For example, if one view prefers at least `2` points on its bottom edge, and the next view prefers at least `8` points on its top edge, the distance method returns `8`, because that’s the smallest value that satisfies both preferences.

Update the placement calculations to use the spacing values:

```swift
var point = bounds.origin
for (index, subview) in subviews.enumerated() {
    if index > 0 { point.y += spacing[index - 1] } // Add spacing.
    subview.place(at: point, anchor: .topLeading, proposal: .unspecified)
    point.y += subview.dimensions(in: .unspecified).height
}
```

Be sure that you use computations during placement that are consistent with those in your implementation of other protocol methods for a given set of inputs. For example, if you add spacing during placement, make sure your implementation of sizeThatFits(proposal:subviews:cache:) accounts for the extra space. Similarly, if the sizing method returns different values for different size proposals, make sure the placement method responds to its `proposal` input in the same way.

## See Also

### Sizing the container and placing subviews

- **sizeThatFits(proposal:subviews:cache:)**: Returns the size of the composite view, given a proposed size and the view’s subviews.
- **Layout.Subviews**: A collection of proxies for the subviews of a layout view.



================================================================================
# Instance Method: spacing(subviews:cache:)
================================================================================

**Framework**: SwiftUI
**Availability**: iOS 16.0, iPadOS 16.0, Mac Catalyst 16.0, macOS 13.0, tvOS 16.0, visionOS 1.0, watchOS 9.0

Returns the preferred spacing values of the composite view.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS
```swift
func spacing(subviews: Self.Subviews, cache: inout Self.Cache) -> ViewSpacing
```

### Parameters

- **subviews**: A collection of proxy instances that represent the views that the container arranges. You can use the proxies in the collection to get information about the subviews as you determine how much spacing the container prefers around it.
- **cache**: Optional storage for calculated data that you can share among the methods of your custom layout container. See makeCache(subviews:) for details.

## Return Value

A ViewSpacing instance that describes the preferred spacing around the container view.

## Discussion

Implement this method to provide custom spacing preferences for a layout container. The value you return affects the spacing around the container, but it doesn’t affect how the container arranges subviews relative to one another inside the container.

Create a custom ViewSpacing instance for your container by initializing one with default values, and then merging that with spacing instances of certain subviews. For example, if you define a basic vertical stack that places subviews in a column, you could use the spacing preferences of the subview edges that make contact with the container’s edges:

```swift
extension BasicVStack {
    func spacing(subviews: Subviews, cache: inout ()) -> ViewSpacing {
        var spacing = ViewSpacing()

        for index in subviews.indices {
            var edges: Edge.Set = [.leading, .trailing]
            if index == 0 { edges.formUnion(.top) }
            if index == subviews.count - 1 { edges.formUnion(.bottom) }
            spacing.formUnion(subviews[index].spacing, edges: edges)
        }

        return spacing
    }
}
```

In the above example, the first and last subviews contribute to the spacing above and below the container, respectively, while all subviews affect the spacing on the leading and trailing edges.

If you don’t implement this method, the protocol provides a default implementation that merges the spacing preferences across all subviews on all edges.

## Default Implementations

### Layout Implementations

- `func spacing(subviews: Self.Subviews, cache: inout Self.Cache) -> ViewSpacing`
  Returns the union of all subview spacing.

## See Also

### Reporting layout container characteristics

- **explicitAlignment(of:in:proposal:subviews:cache:)**: Returns the position of the specified horizontal alignment guide along the x axis.
- **layoutProperties**: Properties of a layout container.



================================================================================
# Structure: LayoutSubview
================================================================================

**Framework**: SwiftUI
**Availability**: iOS 16.0, iPadOS 16.0, Mac Catalyst 16.0, macOS 13.0, tvOS 16.0, visionOS 1.0, watchOS 9.0

A proxy that represents one subview of a layout.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS
```swift
struct LayoutSubview
```

## Overview

This type acts as a proxy for a view that your custom layout container places in the user interface. Layout protocol methods receive a LayoutSubviews collection that contains exactly one proxy for each of the subviews arranged by your container.

Use a proxy to get information about the associated subview, like its dimensions, layout priority, or custom layout values. You also use the proxy to tell its corresponding subview where to appear by calling the proxy’s place(at:anchor:proposal:) method. Do this once for each subview from your implementation of the layout’s placeSubviews(in:proposal:subviews:cache:) method.

You can read custom layout values associated with a subview by using the property’s key as an index on the subview. For more information about defining, setting, and reading custom values, see LayoutValueKey.

## Topics

### Placing the subview

- `func place(at: CGPoint, anchor: UnitPoint, proposal: ProposedViewSize)`
  Assigns a position and proposed size to the subview.

### Getting subview characteristics

- `func dimensions(in: ProposedViewSize) -> ViewDimensions`
  Asks the subview for its dimensions and alignment guides.

- `func sizeThatFits(ProposedViewSize) -> CGSize`
  Asks the subview for its size.

- `var spacing: ViewSpacing`
  The subviews’s preferred spacing values.

- `var priority: Double`
  The layout priority of the subview.

### Getting custom values

- `subscript<K>(K.Type) -> K.Value`
  Gets the value for the subview that’s associated with the specified key.

### Instance Properties

- `var containerValues: ContainerValues`
  The container values associated with the given subview.

## Relationships

### Conforms To
- Equatable

## See Also

### Creating a custom layout container

- **Composing custom layouts with SwiftUI**: Arrange views in your app’s interface using layout tools that SwiftUI provides.
- **Layout**: A type that defines the geometry of a collection of views.
- **LayoutSubviews**: A collection of proxy values that represent the subviews of a layout view.



================================================================================
# Structure: LayoutSubviews
================================================================================

**Framework**: SwiftUI
**Availability**: iOS 16.0, iPadOS 16.0, Mac Catalyst 16.0, macOS 13.0, tvOS 16.0, visionOS 1.0, watchOS 9.0

A collection of proxy values that represent the subviews of a layout view.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS
```swift
struct LayoutSubviews
```

## Overview

You receive a `LayoutSubviews` input to your implementations of Layout protocol methods, like placeSubviews(in:proposal:subviews:cache:) and sizeThatFits(proposal:subviews:cache:). The `subviews` parameter (which the protocol aliases to the Subviews type) is a collection that contains proxies for the layout’s subviews (of type LayoutSubview). The proxies appear in the collection in the same order that they appear in the ViewBuilder input to the layout container. Use the proxies to perform layout operations.

Access the proxies in the collection as you would the contents of any Swift random-access collection. For example, you can enumerate all of the subviews and their indices to inspect or operate on them:

```swift
for (index, subview) in subviews.enumerated() {
    // ...
}
```

## Topics

### Getting the layout direction

- `var layoutDirection: LayoutDirection`
  The layout direction inherited by the container view.

### Accessing subviews

- `subscript(_:)`
  Gets the subview proxies in the specified range.

- `var startIndex: Int`
  The index of the first subview.

- `var endIndex: Int`
  An index that’s one higher than the last subview.

- `typealias Element`
  A type that contains a proxy value.

- `typealias Index`
  A type that you can use to index proxy values.

- `typealias SubSequence`
  A type that contains a subsequence of proxy values.

## Relationships

### Conforms To
- BidirectionalCollection
- Collection
- Equatable
- RandomAccessCollection
- Sendable
- SendableMetatype
- Sequence

## See Also

### Creating a custom layout container

- **Composing custom layouts with SwiftUI**: Arrange views in your app’s interface using layout tools that SwiftUI provides.
- **Layout**: A type that defines the geometry of a collection of views.
- **LayoutSubview**: A proxy that represents one subview of a layout.



================================================================================
# Sample Code: Composing custom layouts with SwiftUI
================================================================================

**Framework**: SwiftUI
**Availability**: iOS 16.0, iPadOS 16.0, Mac Catalyst 16.0, macOS 13.0, Xcode 14.0

Arrange views in your app’s interface using layout tools that SwiftUI provides.

## Overview

This sample app demonstrates many of the layout tools that SwiftUI provides by building an interface that enables people to vote for their favorite kind of pet. The app offers buttons to vote for a specific pet type, and displays the vote counts and relative rankings of the various contenders on a leaderboard. It also shows avatars for the pets, arranged in a way that reflects the current rankings.

[Image: composing-custom-layouts-with-swiftui-overview.png]

> **NOTE**
> This sample code project is associated with WWDC22 session .
> 

### Arrange views in two dimensions with a grid

To draw a leaderboard in the middle of the display that shows vote counts and percentages, the sample uses a Grid view.

[Image: composing-custom-layouts-with-swiftui-leaderboard.png]

The grid contains a GridRow inside a ForEach, where each view in the row creates a column cell. So the first view appears in the first column, the second in the second column, and so on. Because the Divider appears outside of a grid row instance, it creates a row that spans the width of the grid.

```swift
Grid(alignment: .leading) {
    ForEach(model.pets) { pet in
        GridRow {
            Text(pet.type)
            ProgressView(
                value: Double(pet.votes),
                total: Double(max(1, model.totalVotes))) // Avoid dividing by zero.
            Text("\(pet.votes)")
                .gridColumnAlignment(.trailing)
        }

        Divider()
    }
}
```

The sample initializes the grid with leading-edge alignment, which applies to every cell in the grid. Meanwhile, the gridColumnAlignment(_:) view modifier that appears on the vote count cell overrides the alignment of cells in that column to use trailing-edge alignment.

### Create a custom equal-width layout

The app offers buttons for voting at the bottom of the interface.

[Image: composing-custom-layouts-with-swiftui-voting-buttons.png]

To ensure the buttons all have the same width, but are no wider than the widest button text, the app creates a custom layout container type that conforms to the Layout protocol. The equal-width horizontal stack (`MyEqualWidthHStack`) measures the ideal sizes of all its subviews, and offers the widest ideal size to each subview.

The custom stack implements the protocol’s two required methods. First, sizeThatFits(proposal:subviews:cache:) reports the container’s size, given a set of subviews.

```swift
func sizeThatFits(
    proposal: ProposedViewSize,
    subviews: Subviews,
    cache: inout Void
) -> CGSize {
    guard !subviews.isEmpty else { return .zero }

    let maxSize = maxSize(subviews: subviews)
    let spacing = spacing(subviews: subviews)
    let totalSpacing = spacing.reduce(0) { $0 + $1 }

    return CGSize(
        width: maxSize.width * CGFloat(subviews.count) + totalSpacing,
        height: maxSize.height)
}
```

This method combines the largest size in each dimension with the horizontal spacing between subviews to find the container’s total size. Then, placeSubviews(in:proposal:subviews:cache:) tells each of the subviews where to appear within the layout’s bounds.

```swift
func placeSubviews(
    in bounds: CGRect,
    proposal: ProposedViewSize,
    subviews: Subviews,
    cache: inout Void
) {
    guard !subviews.isEmpty else { return }

    let maxSize = maxSize(subviews: subviews)
    let spacing = spacing(subviews: subviews)

    let placementProposal = ProposedViewSize(width: maxSize.width, height: maxSize.height)
    var nextX = bounds.minX + maxSize.width / 2

    for index in subviews.indices {
        subviews[index].place(
            at: CGPoint(x: nextX, y: bounds.midY),
            anchor: .center,
            proposal: placementProposal)
        nextX += maxSize.width + spacing[index]
    }
}
```

The method creates a single size proposal for the subviews, and then uses that, along with a point that changes for each subview, to arrange the buttons in a horizontal line with default spacing.

### Choose the view that fits

The size of the voting buttons depends on the width of the text they contain. For people that speak another language or that use a larger text size, the horizontally arranged buttons might not fit in the display. So the app uses ViewThatFits to let SwiftUI choose between a horizontal and a vertical arrangement of the buttons for the one that fits in the available space.

```swift
ViewThatFits { // Choose the first view that fits.
    MyEqualWidthHStack { // Arrange horizontally if it fits...
        Buttons()
    }
    MyEqualWidthVStack { // ...or vertically, otherwise.
        Buttons()
    }
}
```

To ensure that the buttons maintain their equal-width property when arranged vertically, the app uses a custom equal-width vertical stack (`MyEqualWidthVStack`) that’s very similar to the horizontal version.

### Improve layout efficiency with a cache

The methods of the Layout protocol take a bidirectional `cache` parameter. The cache provides access to optional storage that’s shared among all the methods of a particular layout instance. To demonstrate the use of a cache, the sample app’s equal-width vertical layout creates storage to share size and spacing calculations between its sizeThatFits(proposal:subviews:cache:) and placeSubviews(in:proposal:subviews:cache:) implementations.

First, the layout defines a `CacheData` type for the storage.

```swift
struct CacheData {
    let maxSize: CGSize
    let spacing: [CGFloat]
    let totalSpacing: CGFloat
}
```

It then implements the protocol’s optional makeCache(subviews:) method to do the calculations for a set of subviews, returning a value of the type defined above.

```swift
func makeCache(subviews: Subviews) -> CacheData {
    let maxSize = maxSize(subviews: subviews)
    let spacing = spacing(subviews: subviews)
    let totalSpacing = spacing.reduce(0) { $0 + $1 }

    return CacheData(
        maxSize: maxSize,
        spacing: spacing,
        totalSpacing: totalSpacing)
}
```

If the subviews change, SwiftUI calls the layout’s updateCache(_:subviews:) method. The default implementation of that method calls makeCache(subviews:) again, which recalculates the data. Then the `sizeThatFits(proposal:subviews:cache:)` and `placeSubviews(in:proposal:subviews:cache:)` methods make use of their `cache` parameter to retrieve the data. For example, `placeSubviews(in:proposal:subviews:cache:)` reads the size and the spacing array from the cache.

```swift
let maxSize = cache.maxSize
let spacing = cache.spacing
```

Contrast this with the equal-width horizontal stack, which doesn’t use a cache, and instead calculates the size and spacing information every time it needs that information.

> **NOTE**
> Most simple layouts, including the equal-width vertical stack, don’t gain much efficiency from using a cache. Developers can profile their app with Instruments to find out whether a particular layout type actually benefits from a cache.
> 

### Create a custom radial layout with an offset

To display the pet avatars in a circle, the app defines a radial layout (`MyRadialLayout`).

[Image: composing-custom-layouts-with-swiftui-avatars.png]

Like other custom layouts, this layout needs the two required methods. For sizeThatFits(proposal:subviews:cache:), the layout fills the available space by returning whatever size its container proposes.

```swift
proposal.replacingUnspecifiedDimensions()
```

The app uses the proposal’s replacingUnspecifiedDimensions(by:) method to convert the proposal into a concrete size. Then, to place subviews, the layout rotates a vector, translates the vector to the middle of the placement region, and uses that as the anchor for the subview.

```swift
for (index, subview) in subviews.enumerated() {
    // Find a vector with an appropriate size and rotation.
    var point = CGPoint(x: 0, y: -radius)
        .applying(CGAffineTransform(
            rotationAngle: angle * Double(index) + offset))

    // Shift the vector to the middle of the region.
    point.x += bounds.midX
    point.y += bounds.midY

    // Place the subview.
    subview.place(at: point, anchor: .center, proposal: .unspecified)
}
```

The offset that the app applies to the rotation accounts for the current rankings, placing higher-ranked pets closer to the top of the interface. The app stores ranks on the subviews using the LayoutValueKey protocol, and then reads the values to calculate the offset before placing views.

### Animate transitions between layouts

The radial layout can calculate an offset that creates an appropriate arrangement for all but one set of rankings: there’s no way to show a three-way tie with the avatars in a circle. To resolve this, the app detects this condition, and uses it to put the avatars in a line instead, using a the HStackLayout type, which is a version of the built-in HStack that conforms to the Layout protocol. To transition between these layout types, the app uses the AnyLayout type.

```swift
let layout = model.isAllWayTie ? AnyLayout(HStackLayout()) : AnyLayout(MyRadialLayout())

Podium()
    .overlay(alignment: .top) {
        layout {
            ForEach(model.pets) { pet in
                Avatar(pet: pet)
                    .rank(model.rank(pet))
            }
        }
        .animation(.default, value: model.pets)
    }
```

Because the structural identity of the views remains the same throughout, the animation(_:value:) view modifier creates animated transitions between layout types. The modifier also animates radial layout changes that result from changes in the rankings because the calculated offsets depend on the same pet data.

### Build documentation for the app

To see more information about the symbols defined by this app, you can build the app’s documentation. Open the project in Xcode and select Product > Build Documentation.

For information about how to include documentation in your own apps, see docc.

## See Also

### Creating a custom layout container

- **Layout**: A type that defines the geometry of a collection of views.
- **LayoutSubview**: A proxy that represents one subview of a layout.
- **LayoutSubviews**: A collection of proxy values that represent the subviews of a layout view.



================================================================================
# Structure: ProposedViewSize
================================================================================

**Framework**: SwiftUI
**Availability**: iOS 16.0, iPadOS 16.0, Mac Catalyst 16.0, macOS 13.0, tvOS 16.0, visionOS 1.0, watchOS 9.0

A proposal for the size of a view.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS
```swift
@frozen struct ProposedViewSize
```

## Overview

During layout in SwiftUI, views choose their own size, but they do that in response to a size proposal from their parent view. When you create a custom layout using the Layout protocol, your layout container participates in this process using `ProposedViewSize` instances. The layout protocol’s methods take a proposed size input that you can take into account when arranging views and calculating the size of the composite container. Similarly, your layout proposes a size to each of its own subviews when it measures and places them.

Layout containers typically measure their subviews by proposing several sizes and looking at the responses. The container can use this information to decide how to allocate space among its subviews. A layout might try the following special proposals:

- The zero proposal; the view responds with its minimum size.
- The infinity proposal; the view responds with its maximum size.
- The unspecified proposal; the view responds with its ideal size.

A layout might also try special cases for one dimension at a time. For example, an HStack might measure the flexibility of its subviews’ widths, while using a fixed value for the height.

## Topics

### Getting standard proposals

- `static let zero: ProposedViewSize`
  A size proposal that contains zero in both dimensions.

- `static let infinity: ProposedViewSize`
  A size proposal that contains infinity in both dimensions.

- `static let unspecified: ProposedViewSize`
  The proposed size with both dimensions left unspecified.

### Creating a custom size proposal

- `init(CGSize)`
  Creates a new proposed size from a specified size.

- `init(width: CGFloat?, height: CGFloat?)`
  Creates a new proposed size using the specified width and height.

### Getting the proposal’s dimensions

- `var height: CGFloat?`
  The proposed vertical size measured in points.

- `var width: CGFloat?`
  The proposed horizontal size measured in points.

### Modifying a proposal

- `func replacingUnspecifiedDimensions(by: CGSize) -> CGSize`
  Creates a new proposal that replaces unspecified dimensions in this proposal with the corresponding dimension of the specified size.

## Relationships

### Conforms To
- BitwiseCopyable
- Copyable
- Equatable
- Sendable
- SendableMetatype

## See Also

### Configuring a custom layout

- **LayoutProperties**: Layout-specific properties of a layout container.
- **ViewSpacing**: A collection of the geometric spacing preferences of a view.



================================================================================
# Instance Method: sizeThatFits(_:)
================================================================================

**Framework**: UIKit
**Availability**: iOS , iPadOS , Mac Catalyst , tvOS , visionOS 

Asks the view to calculate and return the size that best fits the specified size.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS
```swift
func sizeThatFits(_ size: CGSize) -> CGSize
```

### Parameters

- **size**: The size for which the view should calculate its best-fitting size.

## Return Value

A new size that fits the receiver’s subviews.

## Discussion

The default implementation of this method returns the existing size of the view. Subclasses can override this method to return a custom value based on the desired layout of any subviews. For example, a UISwitch object returns a fixed size value that represents the standard size of a switch view, and a UIImageView object returns the size of the image it is currently displaying.

This method does not resize the receiver.

## See Also

### Related Documentation

- **frame**: The frame rectangle, which describes the view’s location and size in its superview’s coordinate system.
- **bounds**: The bounds rectangle, which describes the view’s location and size in its own coordinate system.

### Configuring the resizing behavior

- **contentMode**: A flag used to determine how a view lays out its content when its bounds change.
- **UIView.ContentMode**: Options to specify how a view adjusts its content when its size changes.
- **sizeToFit()**: Resizes and moves the receiver view so it just encloses its subviews.
- **autoresizesSubviews**: A Boolean value that determines whether the receiver automatically resizes its subviews when its bounds change.
- **autoresizingMask**: An integer bit mask that determines how the receiver resizes itself when its superview’s bounds change.



================================================================================
# Instance Method: systemLayoutSizeFitting(_:)
================================================================================

**Framework**: UIKit
**Availability**: iOS 6.0, iPadOS 6.0, Mac Catalyst 13.1, tvOS , visionOS 1.0

Returns the optimal size of the view based on its current constraints.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS
```swift
func systemLayoutSizeFitting(_ targetSize: CGSize) -> CGSize
```

### Parameters

- **targetSize**: The size that you prefer for the view. To obtain a view that is as small as possible, specify the constant layoutFittingCompressedSize. To obtain a view that is as large as possible, specify the constant layoutFittingExpandedSize.

## Return Value

The optimal size for the view.

## Discussion

This method returns a size value for the view that optimally satisfies the view’s current constraints and is as close to the value in the `targetSize` parameter as possible. This method does not actually change the size of the view.

## See Also

### Measuring in Auto Layout

- **systemLayoutSizeFitting(_:withHorizontalFittingPriority:verticalFittingPriority:)**: Returns the optimal size of the view based on its constraints and the specified fitting priorities.
- **intrinsicContentSize**: The natural size for the receiving view, considering only properties of the view itself.
- **invalidateIntrinsicContentSize()**: Invalidates the view’s intrinsic content size.
- **contentCompressionResistancePriority(for:)**: Returns the priority with which a view resists being made smaller than its intrinsic size.
- **setContentCompressionResistancePriority(_:for:)**: Sets the priority with which a view resists being made smaller than its intrinsic size.
- **contentHuggingPriority(for:)**: Returns the priority with which a view resists being made larger than its intrinsic size.
- **setContentHuggingPriority(_:for:)**: Sets the priority with which a view resists being made larger than its intrinsic size.



================================================================================
# Instance Method: systemLayoutSizeFitting(_:withHorizontalFittingPriority:verticalFittingPriority:)
================================================================================

**Framework**: UIKit
**Availability**: iOS 8.0, iPadOS 8.0, Mac Catalyst 13.1, tvOS , visionOS 1.0

Returns the optimal size of the view based on its constraints and the specified fitting priorities.

## Declaration

Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS
```swift
func systemLayoutSizeFitting(_ targetSize: CGSize, withHorizontalFittingPriority horizontalFittingPriority: UILayoutPriority, verticalFittingPriority: UILayoutPriority) -> CGSize
```

### Parameters

- **targetSize**: The size that you prefer for the view. To obtain a view that is as small as possible, specify the constant layoutFittingCompressedSize. To obtain a view that is as large as possible, specify the constant layoutFittingExpandedSize.
- **horizontalFittingPriority**: The priority for horizontal constraints. Specify fittingSizeLevel to get a width that is as close as possible to the width value of `targetSize`.
- **verticalFittingPriority**: The priority for vertical constraints. Specify fittingSizeLevel to get a height that is as close as possible to the height value of `targetSize`.

## Return Value

The optimal size for the view based on the provided constraint priorities.

## Discussion

Use this method when you want to prioritize the view’s constraints when determining the best possible size of the view.  This method does not actually change the size of the view.

## See Also

### Measuring in Auto Layout

- **systemLayoutSizeFitting(_:)**: Returns the optimal size of the view based on its current constraints.
- **intrinsicContentSize**: The natural size for the receiving view, considering only properties of the view itself.
- **invalidateIntrinsicContentSize()**: Invalidates the view’s intrinsic content size.
- **contentCompressionResistancePriority(for:)**: Returns the priority with which a view resists being made smaller than its intrinsic size.
- **setContentCompressionResistancePriority(_:for:)**: Sets the priority with which a view resists being made smaller than its intrinsic size.
- **contentHuggingPriority(for:)**: Returns the priority with which a view resists being made larger than its intrinsic size.
- **setContentHuggingPriority(_:for:)**: Sets the priority with which a view resists being made larger than its intrinsic size.
